//! What one drives past fast keeps finer textures.
//!
//! The title streams textures in four levels, 0 the coarsest. Before it loads a finer one it asks what it may become
//! ([`MAY`], nine calls). In a vehicle, from 28 metres a second on (100 km/h), a thing of less than 7 metres may have none
//! but the coarsest, even where a finer one is there already, and a larger one the third of the four at the most, or only
//! the second. A console's disk is the likely reason.
//!
//! Where that function goes on for a finer level at such a speed, and only there ([`FAST_AT`]), it comes here. With the
//! switch on, small things may have the third level, and the others the one they ask for. While the card fills up, it is
//! what the title says, but never less than there is: that would have to be read again.
//!
//! After LarpSandwich Native by MochaMishu (`at_speed.rs`, c7ed371), which has it from Vodka 0.9.2 (`stream_speed.rs`), and
//! both the idea from Jarvis-69's and bogdy's forks; GPL-3.0-or-later.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use pengvin_mod::Host;
use pengvin_mod::config::ConfigId;

use crate::textures;

/// `(wanted, now, thing) -> level`. Only the lowest byte of the answer is looked at.
#[cfg(test)]
const MAY: usize = 0x4FC_AB50;
/// In it, `test r8, r8; je`: behind the ways out for a level that is there, on foot and below that speed.
pub const FAST_AT: usize = 0x4FC_AB72;
pub const FAST: [u8; 5] = [0x4D, 0x85, 0xC0, 0x74, 0x13];
/// While this is set, a large thing may have the second level only.
const MARK: usize = 0x98D_7820;
/// Of a thing: its radius, and from which on it is a large one.
const RADIUS: usize = 0xC8;
const LARGE: f32 = 7.0;

/// The key, the label and the description of the switch.
pub const TEXT: [&str; 3] = [
    "speed",
    "Finer textures at speed",
    "Above 100 km/h the game leaves signs, cars and walls you pass on coarse textures. This lets them have finer ones, \
     as long as the card has room.",
];

/// Where the title is.
static BASE: AtomicUsize = AtomicUsize::new(0);
static ON: AtomicBool = AtomicBool::new(false);

/// What a thing may become at speed that is on the level `now` and wants a finer one.
fn level(on: bool, room: bool, wanted: u8, now: u8, large: bool, marked: bool) -> u8 {
    let title = match (large, marked) {
        (false, _) => 0,
        (true, true) => 1,
        (true, false) => wanted.min(2),
    };
    match (on, room) {
        (false, _) => title,
        (true, true) if large => wanted,
        (true, true) => wanted.min(2),
        (true, false) => title.max(now),
    }
}

/// The rest of the title's function, which jumps here with its own arguments and the way back to whoever called it.
unsafe extern "win64" fn fast(wanted: u8, now: u8, thing: usize) -> u32 {
    // SAFETY: a mark of the title's, and the radius of a thing of its or of none, as its own function reads them. (A radius
    // that is no number is a large one there.)
    let (large, marked) = unsafe {
        let small = thing == 0 || ((thing + RADIUS) as *const f32).read_unaligned() < LARGE;
        (!small, ((BASE.load(Ordering::Relaxed) + MARK) as *const u8).read_volatile() != 0)
    };
    level(ON.load(Ordering::Relaxed), textures::room(), wanted, now, large, marked).into()
}

/// `jmp [rip]; to`: from near the title to anywhere.
fn far_jump(to: usize) -> [u8; 14] {
    let mut code = [0xFF, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    code[6..].copy_from_slice(&to.to_le_bytes());
    code
}

/// `jmp stub` at `at`, or nothing when it is out of reach.
fn jump(at: usize, stub: usize) -> Option<[u8; 5]> {
    let way = i32::try_from(stub as i64 - (at as i64 + 5)).ok()?;
    let [a, b, c, d] = way.to_le_bytes();
    Some([0xE9, a, b, c, d])
}

unsafe extern "C" fn changed(_: usize, _: ConfigId, on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// Puts the switch in the menu. It counts at once.
pub fn settings(host: &Host) {
    let settings = host.config();
    let [key, label, description] = TEXT;
    let id = settings.register_bool(key, label, description, true, Some(changed), 0);
    ON.store(id.is_none_or(|id| settings.get_bool(id)), Ordering::Relaxed);
}

/// Has the function end here when the title starts.
pub fn place(host: &Host) -> Result<(), String> {
    let base = host.title_base();
    BASE.store(base, Ordering::Relaxed);
    let at = base + FAST_AT;
    // SAFETY: whole code that is reached by the jump below alone.
    let stub = unsafe { host.hooks().alloc_near_stub(&far_jump(fast as *const () as usize)) };
    let stub = stub.ok_or("no memory within reach of the title")?;
    let jump = jump(at, stub).ok_or("the memory found is out of reach")?;
    // SAFETY: two whole instructions (the host compares them) that nothing jumps between. Nothing is on the stack there but
    // the way back, and the three arguments are still where a caller puts them, so `fast` is as if called in its place.
    if !unsafe { host.hooks().stage_patch(at, &FAST, &jump) } {
        return Err(format!("title+{FAST_AT:#x} is not the place this is for"));
    }
    // Without an answer about the card, nothing is finer, but nothing is read twice either.
    textures::watch_card(host)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_copy::{self, Running};
    use iced_x86::{Decoder, DecoderOptions, InstructionInfoFactory, Mnemonic, OpAccess, Register};

    /// The nine calls of [`MAY`].
    const CALLS: [usize; 9] = [
        0x25_454E, 0x25_4676, 0x62_BF40, 0x62_C170, 0x21F_AEB2, 0x4FC_A73C, 0x4FC_A7CB, 0x548_E7AD, 0x548_E81E,
    ];

    #[test]
    fn finer_while_there_is_room_and_nothing_taken_back() {
        // (Large, marked: what the title says, and what it is with room.)
        for (large, marked, title, finer) in [(false, false, 0, 2), (false, true, 0, 2), (true, false, 2, 3), (true, true, 1, 3)] {
            for room in [false, true] {
                assert_eq!(level(false, room, 3, 0, large, marked), title);
            }
            assert_eq!(level(true, true, 3, 0, large, marked), finer);
            assert_eq!(level(true, true, 1, 0, large, marked), 1, "no more than is wanted");
            assert_eq!(level(true, false, 3, 0, large, marked), title);
            assert_eq!(level(true, false, 3, 2, large, marked), 2, "what is there stays");
        }
        for (wanted, now) in (1..4).flat_map(|wanted| (0..wanted).map(move |now| (wanted, now))) {
            for (large, marked, room) in [(false, false, true), (true, false, true), (true, true, true), (false, false, false), (true, true, false)] {
                let to = level(true, room, wanted, now, large, marked);
                assert!((now..=wanted).contains(&to), "{wanted} {now} {large} {marked} {room}: {to}");
            }
        }
    }

    #[test]
    fn the_jumps_go_where_they_should() {
        let code = jump(0x1_44FC_AB72, 0x1_4B07_0000).unwrap();
        let i = Decoder::with_ip(64, &code, 0x1_44FC_AB72, DecoderOptions::NONE).decode();
        assert_eq!((i.mnemonic(), i.len(), i.near_branch64()), (Mnemonic::Jmp, 5, 0x1_4B07_0000));
        assert_eq!(jump(0x1_44FC_AB72, 0x2_44FC_AB72), None);
        let far = far_jump(0x7FFE_1234_5678_9ABC);
        let i = Decoder::with_ip(64, &far, 0x1000, DecoderOptions::NONE).decode();
        assert_eq!((i.mnemonic(), i.ip_rel_memory_address()), (Mnemonic::Jmp, 0x1006));
        assert_eq!(far[6..], 0x7FFE_1234_5678_9ABCusize.to_le_bytes());
    }

    /// Who calls the function counts on no register that a call may change, on any way on from there: what comes instead may
    /// use others than it did.
    #[test]
    fn the_calls_are_the_titles_and_keep_nothing_in_the_way() {
        use iced_x86::FlowControl::*;
        let Some(title) = title_copy::read() else { return };
        assert_eq!(title[FAST_AT..FAST_AT + 5], FAST);
        let may_change = |register: Register| {
            let whole = register.full_register();
            use Register::*;
            (matches!(whole, RCX | RDX | R8 | R9 | R10 | R11) || whole.is_zmm() && whole.number() < 6).then_some(whole)
        };
        let mut info = InstructionInfoFactory::new();
        for from in CALLS {
            let call = Decoder::with_ip(64, &title[from..from + 5], from as u64, DecoderOptions::NONE).decode();
            assert_eq!((call.mnemonic(), call.near_branch64()), (Mnemonic::Call, MAY as u64));
            // Where to go on, and what has been written anew by then. A place is looked at again with less than before.
            let mut ways = vec![(call.next_ip(), Vec::<Register>::new())];
            let mut been: std::collections::HashMap<u64, Vec<Register>> = Default::default();
            let mut steps = 0;
            while let Some((mut at, mut new)) = ways.pop() {
                loop {
                    steps += 1;
                    assert!(steps < 200_000, "+{from:#x}");
                    if let Some(had) = been.get_mut(&at) {
                        if had.iter().all(|register| new.contains(register)) {
                            break;
                        }
                        had.retain(|register| new.contains(register));
                        new = had.clone();
                    } else {
                        been.insert(at, new.clone());
                    }
                    let i = Decoder::with_ip(64, &title[at as usize..at as usize + 16], at, DecoderOptions::NONE).decode();
                    assert!(!i.is_invalid(), "+{at:#x}");
                    // (A call changes them all, and has its own arguments put there before.)
                    if matches!(i.flow_control(), Call | IndirectCall | Return | Interrupt | Exception) {
                        break;
                    }
                    // (This one only clears the upper halves, and counts as reading the lower.)
                    if i.mnemonic() == Mnemonic::Vzeroupper {
                        at = i.next_ip();
                        continue;
                    }
                    let used: Vec<_> = info.info(&i).used_registers().iter().filter_map(|u| Some((may_change(u.register())?, u.access()))).collect();
                    for (whole, access) in &used {
                        let reads = matches!(access, OpAccess::Read | OpAccess::ReadWrite | OpAccess::CondRead | OpAccess::ReadCondWrite);
                        assert!(!reads || new.contains(whole), "+{from:#x}: +{at:#x} {i} reads {whole:?}");
                    }
                    for (whole, access) in used {
                        if matches!(access, OpAccess::Write) && !new.contains(&whole) {
                            new.push(whole);
                        }
                    }
                    match i.flow_control() {
                        UnconditionalBranch => at = i.near_branch64(),
                        ConditionalBranch => {
                            ways.push((i.near_branch64(), new.clone()));
                            at = i.next_ip();
                        }
                        IndirectBranch => break,
                        _ => at = i.next_ip(),
                    }
                }
            }
            eprintln!("+{from:#x}: {} instructions looked at", been.len());
            assert!(been.len() > 3);
        }
    }
    /// The title's own function before and after, for everything that makes a difference.
    #[test]
    fn switched_off_it_says_what_the_title_says() {
        const SPEED: usize = 0x98D_7810;
        const DRIVING: usize = 0x98D_781D;
        const LIMIT: usize = 0x98D_7830;
        let Some(title) = Running::new() else { return };
        // SAFETY: memory of this test's own, a copy of the title that nobody else has.
        let put = |at: usize, bytes: &[u8]| unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), (title.base + at) as *mut u8, bytes.len()) };
        // SAFETY: the title's function, which calls nothing.
        let may = unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(u8, u8, usize) -> u32>(title.base + MAY) };
        let things: Vec<Vec<u8>> = [0.5f32, 6.999, 7.0, 40.0, f32::NAN]
            .iter()
            .map(|radius| [vec![0u8; RADIUS], radius.to_le_bytes().to_vec()].concat())
            .collect();
        let things: Vec<usize> = std::iter::once(0).chain(things.iter().map(|thing| thing.as_ptr() as usize)).collect();
        let all = || {
            let mut said = Vec::new();
            for (driving, mark) in [(0u8, 0u8), (1, 0), (1, 1), (2, 0), (0, 1)] {
                for (speed, limit) in [(0.0f32, 28.0f32), (27.9, 28.0), (28.0, 28.0), (60.0, 28.0), (f32::NAN, 28.0), (60.0, f32::NAN)] {
                    put(DRIVING, &[driving]);
                    put(MARK, &[mark]);
                    put(SPEED, &speed.to_le_bytes());
                    put(LIMIT, &limit.to_le_bytes());
                    for (wanted, now) in (0..4u8).flat_map(|wanted| (0..4u8).map(move |now| (wanted, now))) {
                        for &thing in &things {
                            // SAFETY: a thing as far as it is read, or none.
                            let level = unsafe { may(wanted, now, thing) } as u8;
                            said.push((driving == 1 && speed >= limit, wanted, now, things.iter().position(|&t| t == thing).unwrap(), level));
                        }
                    }
                }
            }
            said
        };
        let titles = all();
        assert!(titles.iter().any(|said| said.0 && said.4 == 0 && said.1 == 3) && titles.len() == 5 * 6 * 16 * 6);

        // The jump as [`place`] has it, with the stub behind the title's header, where nothing is.
        const STUB: usize = 0x800;
        BASE.store(title.base, Ordering::Relaxed);
        put(STUB, &far_jump(fast as *const () as usize));
        put(FAST_AT, &jump(title.base + FAST_AT, title.base + STUB).unwrap());
        ON.store(false, Ordering::Relaxed);
        assert_eq!(all(), titles);
        ON.store(true, Ordering::Relaxed);
        for room in [true, false] {
            textures::ROOM.store(room, Ordering::Relaxed);
            for (was, is) in titles.iter().zip(all()) {
                let (fast, wanted, now, thing, title) = *was;
                let large = thing >= 3;
                let right = match (fast && wanted > now, room) {
                    (false, _) => title,
                    (true, true) => if large { wanted } else { wanted.min(2) },
                    (true, false) => title.max(now),
                };
                assert_eq!(is.4, right, "{was:?} with room: {room}");
            }
        }
        ON.store(false, Ordering::Relaxed);
        textures::ROOM.store(false, Ordering::Relaxed);
    }
}
