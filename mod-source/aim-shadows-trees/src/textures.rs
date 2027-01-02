//! Textures are loaded for the size the screen shows, not for the smaller one the upscaler starts from.
//!
//! The title picks the level of a texture to load by how large a thing is in the picture it draws. With an upscaler that
//! picture is smaller than the one shown (2288x960 for 3440x1440 in Quality): the levels loaded are too coarse for the
//! screen, and the finer ones the samplers are told to read are not there.
//!
//! Once a frame, at `title+0xB18F20`, the title writes the scale that makes up for it, two to the power of the upscaler's
//! bias turned round. Every streaming quality sets a flag that has it write a plain 1 instead.
//!
//! Two places are changed, both or none:
//! - the jump that leaves out the 1 ([`FLAG_AT`]) is always taken;
//! - the call that gets the bias ([`BIAS_AT`]) comes here, and is answered with the levels between the two sizes: what the
//!   screen can show and no more. That is 1.5 times as fine in Quality, twice in Performance, and 1 at native size.
//!
//! Finer textures take card memory. Past what Windows lets this process have of the card, it moves blocks out and in again,
//! and the picture stops for a second or more. So a thread of ours asks Windows how much is left, and the extra is taken back
//! before that, and before WingVIn moves geometry off the card to make room. Without an answer there is no extra.
//!
//! From recompdev/tequila (`texture_distance.rs`, 6c821b9a6; GPL-3.0-or-later), adapted there from LarpSandwich Native by
//! MochaMishu. Tequila asks for up to one level more than the screen shows; the amount here and the way it follows the
//! card's memory are this mod's own.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use pengvin_mod::hooks::Regs;
use pengvin_mod::{Host, LogLevel};

/// `je` over the plain 1, to [`BIAS_AT`].
pub const FLAG_AT: usize = 0xB1_8F8A;
pub const FLAG: [u8; 2] = [0x74, 0x0A];
/// The same jump, always taken.
const ALWAYS: [u8; 2] = [0xEB, 0x0A];

/// `call` [`BIAS`]: the title turns the sign of the answer and raises two to it.
pub const BIAS_AT: usize = 0xB1_8F96;
/// `() -> bias`: log2(size drawn / size shown) - 1 with an upscaler, 0 without one.
pub const BIAS: usize = 0x247_5FE0;

/// The most levels ever asked for: a picture drawn at a quarter of the size shown.
const MOST: f32 = 2.0;

const MIB: u64 = 1 << 20;

/// How often the card is looked at, and how far the levels go in that time: a quarter of one a second up, half a one down.
const EVERY: Duration = Duration::from_millis(100);
const UP: f32 = 0.025;
const DOWN: f32 = 0.05;

/// The least time between two lines of the log about the card's memory.
const TELL_EVERY: Duration = Duration::from_secs(30);

/// Where the title is.
static BASE: AtomicUsize = AtomicUsize::new(0);
/// Whether both places are taken: the call goes to the title's function until then.
static BOTH: AtomicU64 = AtomicU64::new(0);
/// The title's bias as last seen, and the levels it is answered with, both as the bits of an `f32`.
static SEEN: AtomicU32 = AtomicU32::new(0);
static LEVELS: AtomicU32 = AtomicU32::new(0);

/// Whether the card has room for all of the extra, by far: [`crate::speed`] goes by it as well.
pub static ROOM: AtomicBool = AtomicBool::new(false);

static STOP: AtomicBool = AtomicBool::new(false);
static WATCH: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// The levels between the size drawn and the size shown.
fn wanted(bias: f32) -> f32 {
    if bias.is_finite() { (-1.0 - bias).clamp(0.0, MOST) } else { 0.0 }
}

/// With this much left on a card of `memory` bytes there is no extra, with twice as much all of it. WingVIn's own figure
/// (`wanted_on_card`): between the two it begins to count a card as full, and below it streamed geometry goes to RAM.
fn near(memory: u64) -> u64 {
    memory / 32 + 96 * MIB
}

/// The part of the extra there is room for, with `left` bytes before Windows' limit.
fn share(left: u64, near: u64) -> f32 {
    (left.saturating_sub(near) as f32 / near as f32).min(1.0)
}

/// One step from `levels` to `to`. With nothing left on the card the extra goes at once.
fn step(levels: f32, to: f32, left: u64) -> f32 {
    if left == 0 {
        0.0
    } else if to < levels {
        (levels - DOWN).max(to)
    } else {
        (levels + UP).min(to)
    }
}

/// In place of the title's function, at that one call.
unsafe extern "C" fn bias(_: usize, regs: *mut Regs) {
    // SAFETY: the host lends this thread's saved registers for the time of the call.
    let regs = unsafe { &mut *regs };
    // SAFETY: the title's function, in the image the hook was placed in ([`place`] had the host compare the call that
    // names it). It takes nothing and reads one number of the title's.
    let title = unsafe {
        let function = std::mem::transmute::<usize, unsafe extern "win64" fn() -> f32>(BASE.load(Ordering::Relaxed) + BIAS);
        function()
    };
    SEEN.store(title.to_bits(), Ordering::Relaxed);
    regs.set_xmm_f32(0, -f32::from_bits(LEVELS.load(Ordering::Relaxed)));
    // Nonzero: the call was made. The title's function answers in `xmm0` alone.
    regs.rax = 1;
}

/// Has both placed when the title starts, or neither.
pub fn place(host: &Host) -> Result<(), String> {
    let base = host.title_base();
    BASE.store(base, Ordering::Relaxed);
    // SAFETY: a direct call (the host compares it) of a function that takes nothing and answers a float; the callback and
    // the gate are this library's, which stays for the process.
    if !unsafe { host.hooks().stage_call(base + BIAS_AT, base + BIAS, Some(bias), None, 0, Some(&BOTH), true) } {
        return Err(format!("title+{BIAS_AT:#x} is not the call this is for"));
    }
    // SAFETY: a short jump (the host compares it) made the same jump without its condition; the way it now always goes is
    // one the title has. The flags it no longer reads are not read behind it either.
    if !unsafe { host.hooks().stage_patch(base + FLAG_AT, &FLAG, &ALWAYS) } {
        // The call stays staged, behind a gate that never opens, on a way the title does not go.
        return Err(format!("title+{FLAG_AT:#x} is not the jump this is for"));
    }
    BOTH.store(1, Ordering::Release);
    watch_card(host)
}

/// Has the card's memory looked at from now on, by one thread for all. Without it the levels stay at 0, the title's own
/// scale of 1, and there is no room for anything.
pub fn watch_card(host: &Host) -> Result<(), String> {
    let mut running = WATCH.lock().unwrap_or_else(PoisonError::into_inner);
    if running.is_none() {
        let host = *host;
        let thread = std::thread::Builder::new().name("textures and card".into()).spawn(move || watch(host));
        *running = Some(thread.map_err(|why| format!("nothing extra is asked for, as the card cannot be watched: {why}"))?);
    }
    Ok(())
}

pub fn room() -> bool {
    ROOM.load(Ordering::Relaxed)
}

/// Ends the thread, which writes to the host's log.
pub fn stop() {
    STOP.store(true, Ordering::Relaxed);
    if let Some(thread) = WATCH.lock().unwrap_or_else(PoisonError::into_inner).take() {
        let _ = thread.join();
    }
}

/// Moves the levels to what the picture's size asks for and the card has room for.
fn watch(host: Host) {
    let card = Card::largest();
    if card.is_none() {
        host.log(LogLevel::Warn, "textures: Windows does not say how full the card is, so nothing extra is asked for");
    }
    let mut levels = 0.0;
    let mut asked = 0.0;
    let mut whole = true;
    let mut told = None::<Instant>;
    while !STOP.load(Ordering::Relaxed) {
        std::thread::sleep(EVERY);
        let want = wanted(f32::from_bits(SEEN.load(Ordering::Relaxed)));
        let left = card.as_ref().and_then(Card::left).unwrap_or(0);
        let part = card.as_ref().map_or(0.0, |card| share(left, card.near));
        levels = step(levels, want * part, left);
        LEVELS.store(levels.to_bits(), Ordering::Relaxed);
        ROOM.store(part == 1.0, Ordering::Relaxed);
        if want != asked {
            asked = want;
            host.log(LogLevel::Info, &format!("textures: wanted {:.2} times as fine, {} MiB left", want.exp2(), left / MIB));
        }
        let now_whole = part == 1.0;
        if want > 0.0 && now_whole != whole && told.is_none_or(|at| at.elapsed() >= TELL_EVERY) {
            whole = now_whole;
            told = Some(Instant::now());
            let what = if whole { "room for all of it again" } else { "less than wanted, the card fills up" };
            host.log(LogLevel::Info, &format!("textures: {what}, {} MiB left, now {:.2} times as fine", left / MIB, levels.exp2()));
        }
    }
}

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const FACTORY1: Guid = Guid(0x770A_AE78, 0xF26F, 0x4DBA, [0xA8, 0x29, 0x25, 0x3C, 0x83, 0xD1, 0xB3, 0x87]);
const ADAPTER3: Guid = Guid(0x6459_67A4, 0x1392, 0x4310, [0xA7, 0x98, 0x80, 0x53, 0xCE, 0x3E, 0x93, 0xFD]);

/// `DXGI_ADAPTER_DESC1`.
#[repr(C)]
struct Description {
    name: [u16; 128],
    ids: [u32; 4],
    memory: usize,
    others: [usize; 2],
    luid: [u32; 2],
    flags: u32,
}

/// `DXGI_ADAPTER_FLAG_SOFTWARE`.
const SOFTWARE: u32 = 2;

/// `DXGI_QUERY_VIDEO_MEMORY_INFO`.
#[repr(C)]
#[derive(Default)]
struct Room {
    budget: u64,
    used: u64,
    reservable: u64,
    reserved: u64,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryExW(name: *const u16, file: usize, flags: u32) -> usize;
    fn GetProcAddress(library: usize, name: *const u8) -> *const c_void;
}

/// `LOAD_LIBRARY_SEARCH_SYSTEM32`: never a `dxgi.dll` that lies beside the program, as ReShade's does.
const FROM_SYSTEM32: u32 = 0x800;

/// # Safety
/// `object` is a live COM object whose table has `slot`, a function of type `F`.
unsafe fn method<F: Copy>(object: *mut c_void, slot: usize) -> F {
    // SAFETY: by the caller.
    unsafe { *(*object.cast::<*const *const c_void>()).add(slot).cast::<F>() }
}

/// # Safety
/// `object` is a COM reference the caller owns and gives up.
unsafe fn release(object: *mut c_void) {
    // SAFETY: by the caller; slot 2 of every COM object is `Release`.
    unsafe { method::<unsafe extern "system" fn(*mut c_void) -> u32>(object, 2)(object) };
}

/// The graphics card with the most memory of its own.
struct Card {
    /// Its `IDXGIAdapter3`, kept for the life of the process.
    adapter: *mut c_void,
    /// [`near`] of its memory.
    near: u64,
}

impl Card {
    fn largest() -> Option<Self> {
        let name: Vec<u16> = "dxgi.dll\0".encode_utf16().collect();
        // SAFETY: a system library that stays loaded, and its function by the type the SDK gives it. The factory and each
        // adapter are released once; the slots are those of IDXGIFactory1 (12) and IDXGIAdapter1 (0 and 10).
        unsafe {
            let make = GetProcAddress(LoadLibraryExW(name.as_ptr(), 0, FROM_SYSTEM32), c"CreateDXGIFactory1".as_ptr().cast());
            if make.is_null() {
                return None;
            }
            let make = std::mem::transmute::<*const c_void, unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> i32>(make);
            let mut factory = std::ptr::null_mut();
            if make(&FACTORY1, &mut factory) < 0 || factory.is_null() {
                return None;
            }
            let next: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 = method(factory, 12);
            let mut best: Option<(u64, *mut c_void)> = None;
            for index in 0..32 {
                let mut adapter = std::ptr::null_mut();
                if next(factory, index, &mut adapter) < 0 || adapter.is_null() {
                    break;
                }
                let describe: unsafe extern "system" fn(*mut c_void, *mut Description) -> i32 = method(adapter, 10);
                let query: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 = method(adapter, 0);
                let mut about: Description = std::mem::zeroed();
                let mut newer = std::ptr::null_mut();
                if describe(adapter, &mut about) >= 0
                    && about.flags & SOFTWARE == 0
                    && best.is_none_or(|(memory, _)| about.memory as u64 > memory)
                    && query(adapter, &ADAPTER3, &mut newer) >= 0
                    && !newer.is_null()
                    && let Some((_, other)) = best.replace((about.memory as u64, newer))
                {
                    release(other);
                }
                release(adapter);
            }
            release(factory);
            best.map(|(memory, adapter)| Self { adapter, near: near(memory) })
        }
    }

    /// What Windows still lets this process have of the card: its budget goes down as other programs take more.
    fn left(&self) -> Option<u64> {
        let mut room = Room::default();
        // SAFETY: a live `IDXGIAdapter3`, whose slot 14 is `QueryVideoMemoryInfo`: of the first card of the group (0), its
        // own memory (0).
        let status = unsafe {
            let ask: unsafe extern "system" fn(*mut c_void, u32, u32, *mut Room) -> i32 = method(self.adapter, 14);
            ask(self.adapter, 0, 0, &mut room)
        };
        (status >= 0).then(|| room.budget.saturating_sub(room.used))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_copy;
    use iced_x86::{Decoder, DecoderOptions, Instruction, Mnemonic, Register};

    /// What the title makes of an answer: two to the power of it, the sign turned.
    fn scale(answer: f32) -> f32 {
        (-answer).exp2()
    }

    #[test]
    fn the_textures_fit_the_size_shown() {
        for (drawn, shown) in [(2288, 3440), (2560, 3840), (2016, 3440), (1720, 3440), (1280, 3840)] {
            let title = (drawn as f32 / shown as f32).log2() - 1.0;
            let times = scale(-wanted(title));
            assert!((times - shown as f32 / drawn as f32).abs() < 1e-4, "{drawn} of {shown} gave {times}");
        }
        // Native size, no upscaler, the player's own bias, and what is no number.
        for title in [-1.0, 0.0, -0.5, 1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(scale(-wanted(title)), 1.0, "{title}");
        }
        assert_eq!(wanted(-9.0), MOST);
    }

    #[test]
    fn the_extra_goes_before_the_card_is_full() {
        // 8, 12 and 16 GB cards.
        for (memory, least) in [(8192, 352), (12_288, 480), (16_337, 606)] {
            let near = near(memory * MIB);
            assert_eq!(near / MIB, least);
            let parts = [0, near / 2, near, near / 4 * 5, near / 2 * 3, near * 2, near * 9].map(|left| share(left, near));
            assert_eq!(parts, [0.0, 0.0, 0.0, 0.25, 0.5, 1.0, 1.0], "{memory}");
        }
    }

    #[test]
    fn the_levels_move_a_little_at_a_time() {
        let plenty = 4096 * MIB;
        let seconds = |mut levels: f32, to: f32, left: u64| {
            let mut steps = 0;
            while levels != to {
                levels = step(levels, to, left);
                steps += 1;
                assert!(steps < 1000);
            }
            steps as f32 * EVERY.as_secs_f32()
        };
        assert!((2.0..2.6).contains(&seconds(0.0, 0.585, plenty)));
        assert!((1.0..1.4).contains(&seconds(0.585, 0.0, plenty)));
        assert_eq!(step(0.585, 0.585, plenty), 0.585);
        assert_eq!(step(0.585, 0.0, 0), 0.0, "nothing left: at once");
    }

    /// The callback as the host calls it, over an image of our own: a function that answers -1.5.
    #[test]
    fn the_callback_answers_with_the_levels() {
        let image = title_copy::reserve(BIAS + 0x1000);
        // vmovss xmm0, [rip+1]; ret; -1.5
        title_copy::commit(image + BIAS, &[0xC5, 0xFA, 0x10, 0x05, 0x01, 0, 0, 0, 0xC3, 0, 0, 0xC0, 0xBF]);
        BASE.store(image, Ordering::Relaxed);
        for levels in [0.0f32, 0.25, 0.585] {
            LEVELS.store(levels.to_bits(), Ordering::Relaxed);
            let mut regs = Regs { rbx: 7, rdi: 8, ..Regs::default() };
            regs.xmm[0] = [0x55 << 32, 0x66];
            // SAFETY: registers of this test's own, over the image above.
            unsafe { bias(0, &mut regs) };
            assert_eq!((regs.rax, regs.rbx, regs.rdi), (1, 7, 8));
            assert_eq!(scale(regs.xmm_f32(0)), levels.exp2());
            assert_eq!(f32::from_bits(SEEN.load(Ordering::Relaxed)), -1.5);
        }
        LEVELS.store(0, Ordering::Relaxed);
    }

    /// Of the card in this PC, if Windows names one: it answers, and with no more than it has.
    #[test]
    fn windows_says_how_full_the_card_is() {
        let Some(card) = Card::largest() else {
            eprintln!("no graphics card: not asked");
            return;
        };
        let left = card.left().expect("an answer");
        assert!(left > 0 && left < (card.near - 96 * MIB + 1) * 32, "{left}");
        eprintln!("{} MiB left, no extra below {}", left / MIB, card.near / MIB);
    }

    #[test]
    fn the_jump_goes_where_it_went() {
        let one = |code: &[u8]| Decoder::with_ip(64, code, FLAG_AT as u64, DecoderOptions::NONE).decode();
        let (was, now) = (one(&FLAG), one(&ALWAYS));
        assert_eq!((was.mnemonic(), now.mnemonic()), (Mnemonic::Je, Mnemonic::Jmp));
        assert_eq!([was.near_branch64(), now.near_branch64()], [BIAS_AT as u64; 2]);
    }

    /// Nothing of the title is run: the way to the scale, the function that is called, and what its answer means.
    #[test]
    fn the_places_are_the_titles() {
        let Some(title) = title_copy::read() else { return };
        let decode = |rva: usize, len: usize| -> Vec<Instruction> {
            Decoder::with_ip(64, &title[rva..rva + len], rva as u64, DecoderOptions::NONE).iter().collect()
        };
        let float = |at: u64| f32::from_le_bytes(title[at as usize..at as usize + 4].try_into().unwrap());
        assert_eq!(title[FLAG_AT..FLAG_AT + 2], FLAG);

        // cmp byte [flag], 0; je; vmovss xmm0, [1.0]; jmp behind; call BIAS; the sign turned; call exp2.
        let code = decode(0xB1_8F83, 0x2A);
        let names: Vec<_> = code.iter().map(Instruction::mnemonic).collect();
        use Mnemonic::*;
        assert_eq!(names, [Cmp, Je, Vmovss, Jmp, Call, Vbroadcastss, Vxorps, Call]);
        assert_eq!((code[1].ip() as usize, code[4].ip() as usize), (FLAG_AT, BIAS_AT));
        assert_eq!(float(code[2].ip_rel_memory_address()), 1.0);
        assert_eq!(code[4].near_branch64(), BIAS as u64);
        assert_eq!(float(code[5].ip_rel_memory_address()).to_bits(), 1 << 31);
        // Both ways meet where the scale is stored, then its square.
        assert_eq!(code[3].near_branch64(), code[7].next_ip());
        let stores = decode(code[7].next_ip() as usize, 0x1C);
        assert_eq!(stores.iter().map(Instruction::mnemonic).collect::<Vec<_>>(), [Cmp, Vmovss, Vmulss, Vmovss]);

        // The function reads one number and answers it.
        let get = decode(BIAS, 9);
        assert_eq!(get.iter().map(Instruction::mnemonic).collect::<Vec<_>>(), [Vmovss, Ret]);
        assert_eq!(get[0].op0_register(), Register::XMM0);

        // That number for an upscaler: log2(ecx / edx) - 1.
        let made = decode(0x28F_19D0, 0x22);
        assert_eq!(
            made.iter().map(Instruction::mnemonic).collect::<Vec<_>>(),
            [Sub, Vcvtsi2ss, Vcvtsi2ss, Vdivss, Call, Vaddss, Add, Ret]
        );
        assert_eq!([made[1].op2_register(), made[2].op2_register()], [Register::ECX, Register::EDX]);
        assert_eq!(float(made[5].ip_rel_memory_address()), -1.0);
    }
}
