//! Taking aim asks for no more of the scene than was there before.
//!
//! The title picks how far each thing of the scene is wanted, and how fine, by the distance times a scale made from the
//! camera's field of view. Aiming narrows the field, the scale goes up, and in one picture everything around the player
//! is asked for as if it were nearer; for ten updates a margin of 80 is added on top. On letting go it all comes back
//! while the camera widens again. Both are work in a burst, at the moment a stutter is felt the most.
//!
//! Two places are changed, both or none:
//! - the store of the margin ([`MARGIN_AT`]) is left out;
//! - the call that makes the scale ([`SCALE_AT`]) comes here. The title's function is called as before; while the player
//!   aims, and until the camera is back ([`BACK_US`] at the most), what it says above 1 is answered with 1.
//!
//! The camera, the controls and what is shown of the zoom are the title's. What is seen through a scope is picked as it
//! is without one, so far things in it may be the simpler ones: that is the price, and why there is a switch.
//!
//! From PengVIn (`aim_selection.rs`, d6752affc; GPL-3.0-or-later).

use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

use pengvin_mod::Host;
use pengvin_mod::hooks::Regs;

/// `vmovss dword ptr [rip+..], xmm0`: the margin's store.
pub const MARGIN_AT: usize = 0x3E5_7433;
pub const MARGIN: [u8; 8] = [0xC5, 0xFA, 0x11, 0x05, 0xCD, 0x23, 0xE1, 0x02];
const NOTHING: [u8; 8] = [0x90; 8];

/// `call` [`SCALE`]: the scale of the scene's view.
pub const SCALE_AT: usize = 0x3E5_7405;
/// `(field of view in degrees) -> its scale`.
pub const SCALE: usize = 0x329_8360;

/// Whether the player aims: the byte the title itself compares right behind the call.
pub const AIMS_AT: usize = 0x98D_7819;

/// The longest way back: the title's scale is at 1 again after 374 to 382 ms. A camera that is paused or replaced on the
/// way does not keep the answer longer.
const BACK_US: u64 = 400_000;

/// Neither aiming nor on the way back.
const IDLE: u64 = 0;
const AIMING: u64 = u64::MAX;

/// Where the title is.
static BASE: AtomicUsize = AtomicUsize::new(0);

/// Whether both places are taken: the call goes to the title's function until then.
static BOTH: AtomicU64 = AtomicU64::new(0);

/// [`IDLE`], [`AIMING`], or when the way back ends. One word, since any worker may ask for the camera.
struct State(AtomicU64);

impl State {
    const fn new() -> Self {
        Self(AtomicU64::new(IDLE))
    }

    /// The scale for a view of `fov` degrees for which the title says `title`, at `now` microseconds.
    fn scale(&self, aims: u8, fov: f32, title: f32, now: u64) -> f32 {
        let next = |was: u64| match aims {
            1 => AIMING,
            0 if fov.is_finite() && title.is_finite() && title > 1.0 => match was {
                // Letting go, and that alone, begins a way back.
                AIMING => now + BACK_US,
                until if now < until => until,
                _ => IDLE,
            },
            _ => IDLE,
        };
        let mut was = self.0.load(Ordering::Relaxed);
        loop {
            let to = next(was);
            if to != was
                && let Err(other) = self.0.compare_exchange_weak(was, to, Ordering::Relaxed, Ordering::Relaxed)
            {
                was = other;
                continue;
            }
            return if to != IDLE && title > 1.0 { 1.0 } else { title };
        }
    }
}

/// In place of the title's function, at that one call: makes the call itself, then has the host leave it out.
unsafe extern "C" fn scale(_: usize, regs: *mut Regs) {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    static CAMERA: State = State::new();
    let base = BASE.load(Ordering::Relaxed);
    // SAFETY: the host lends this thread's saved registers for the time of the call.
    let regs = unsafe { &mut *regs };
    let fov = regs.xmm_f32(0);
    // SAFETY: the title's function and its byte, in the image the hook was placed in ([`place`] had the host compare the
    // call that names the first; the title reads the second next).
    let (title, aims) = unsafe {
        let function = std::mem::transmute::<usize, unsafe extern "win64" fn(f32) -> f32>(base + SCALE);
        (function(fov), ((base + AIMS_AT) as *const u8).read_volatile())
    };
    regs.set_xmm_f32(0, CAMERA.scale(aims, fov, title, START.elapsed().as_micros() as u64));
    // Nonzero: the call was made. The title's function answers in `xmm0` alone.
    regs.rax = 1;
}

/// Has both placed when the title starts, or neither.
pub fn place(host: &Host) -> Result<(), String> {
    let base = host.title_base();
    BASE.store(base, Ordering::Relaxed);
    // SAFETY: a direct call (the host compares it) of a function that takes and answers a float; the callback and the
    // gate are this library's, which stays for the process.
    if !unsafe { host.hooks().stage_call(base + SCALE_AT, base + SCALE, Some(scale), None, 0, Some(&BOTH), true) } {
        return Err(format!("title+{SCALE_AT:#x} is not the call this is for"));
    }
    // SAFETY: a store of its own (the host compares it), made no-ops of the same length: nothing else is written by it,
    // and the flags and registers are as they were.
    if !unsafe { host.hooks().stage_patch(base + MARGIN_AT, &MARGIN, &NOTHING) } {
        // The call stays staged, behind a gate that never opens: the title's function answers.
        return Err(format!("title+{MARGIN_AT:#x} is not the store this is for"));
    }
    BOTH.store(1, Ordering::Release);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_copy;
    use iced_x86::{Decoder, DecoderOptions, Instruction, Mnemonic};

    #[test]
    fn aiming_answers_one_and_never_more_than_the_title() {
        for title in [1.0, 1.038_234_5, 1.311_676_5, 1.868_396_6, 4.0] {
            let s = State::new();
            assert_eq!(s.scale(0, 43.6, title, 0), title, "nobody aims");
            assert_eq!(s.scale(1, 43.6, title, 1), 1.0);
            assert_eq!(s.scale(0, 43.6, title, 2), 1.0, "on the way back");
            assert_eq!(s.scale(2, 43.6, title, 3), title, "a byte that is neither");
        }
        // A wide view's scale is below 1 and stays.
        let s = State::new();
        assert_eq!([s.scale(1, 80.0, 0.9, 0), s.scale(0, 80.0, 0.9, 1)], [0.9; 2]);
    }

    #[test]
    fn the_way_back_ends_with_the_camera_or_with_the_time() {
        let s = State::new();
        s.scale(1, 35.05, 1.312, 1);
        assert_eq!(s.scale(0, 35.05, 1.312, 2), 1.0);
        assert_eq!(s.scale(0, 44.78, 1.005, 360_002), 1.0);
        assert_eq!(s.scale(0, 45.99, 1.0, 382_002), 1.0);
        assert_eq!(s.scale(0, 35.05, 1.312, 390_002), 1.312, "the camera was back: another zoom is the title's");
        // Without the camera coming back.
        s.scale(1, 35.05, 1.312, 1_000_000);
        assert_eq!(s.scale(0, 35.05, 1.312, 1_010_000), 1.0);
        assert_eq!(s.scale(0, 35.05, 1.312, 1_409_999), 1.0);
        assert_eq!(s.scale(0, 35.05, 1.312, 1_410_000), 1.312);
        assert_eq!(s.scale(0, 35.05, 1.312, 1_420_000), 1.312);
    }

    #[test]
    fn aiming_again_begins_anew() {
        let s = State::new();
        s.scale(1, 35.05, 1.312, 0);
        assert_eq!(s.scale(0, 35.05, 1.312, 10_000), 1.0);
        assert_eq!(s.scale(1, 38.03, 1.202, 210_000), 1.0);
        assert_eq!(s.scale(0, 35.05, 1.312, 310_000), 1.0);
        assert_eq!(s.scale(0, 35.05, 1.312, 709_999), 1.0, "400 ms from the second time, not the first");
        assert_eq!(s.scale(0, 35.05, 1.312, 710_000), 1.312);
    }

    #[test]
    fn a_view_that_is_none_ends_the_way_back() {
        for (aims, fov, title) in [(2, 20.0, 1.31), (0, 43.6, 0.95), (0, 20.0, f32::INFINITY), (0, f32::NAN, 1.31)] {
            let s = State::new();
            s.scale(1, 18.18, 2.59, 0);
            assert_eq!(s.scale(aims, fov, title, 1), title);
            assert_eq!(s.scale(0, 18.18, 2.59, 2), 2.59);
        }
        let s = State::new();
        s.scale(1, 18.18, 2.59, 0);
        assert!(s.scale(0, 18.18, f32::NAN, 1).is_nan());
    }

    /// The callback as the host calls it, over an image of our own: a function that answers twice what it gets, and the
    /// byte.
    #[test]
    fn the_callback_makes_the_call_and_has_it_left_out() {
        // The pages of the function and of the byte are far apart: reserve the span, commit the two.
        let image = title_copy::reserve(AIMS_AT + 0x1000);
        // vaddss xmm0, xmm0, xmm0; ret
        title_copy::commit(image + SCALE, &[0xC5, 0xFA, 0x58, 0xC0, 0xC3]);
        title_copy::commit(image + AIMS_AT, &[0]);
        BASE.store(image, Ordering::Relaxed);
        let call = |fov: f32, aims: u8| {
            // SAFETY: the byte just committed, writable and used by this test alone.
            unsafe { ((image + AIMS_AT) as *mut u8).write_volatile(aims) };
            let mut regs = Regs { rbx: 7, rdi: 8, ..Regs::default() };
            regs.xmm[0] = [u64::from(fov.to_bits()) | 0x55 << 32, 0x66];
            // SAFETY: registers of this test's own, over the image above.
            unsafe { scale(0, &mut regs) };
            assert_eq!((regs.rax, regs.rbx, regs.rdi), (1, 7, 8));
            assert_eq!((regs.xmm[0][0] >> 32, regs.xmm[0][1]), (0x55, 0x66));
            regs.xmm_f32(0)
        };
        assert_eq!(call(1.5, 0), 3.0, "nobody aims: what the title says");
        assert_eq!(call(1.5, 1), 1.0, "aiming");
        assert_eq!(call(0.25, 1), 0.5, "below 1 stays");
        assert_eq!(call(1.5, 0), 1.0, "on the way back");
    }

    /// Nothing of the title is run: the call goes to the function named here, and the title compares the byte named here
    /// right behind it.
    #[test]
    fn the_places_are_the_titles() {
        let Some(title) = title_copy::read() else { return };
        let decode = |rva: usize, len: usize| -> Vec<Instruction> {
            Decoder::with_ip(64, &title[rva..rva + len], rva as u64, DecoderOptions::NONE).iter().collect()
        };
        assert_eq!(title[MARGIN_AT..MARGIN_AT + 8], MARGIN);
        let behind = decode(SCALE_AT, MARGIN_AT + MARGIN.len() - SCALE_AT);
        assert_eq!((behind[0].mnemonic(), behind[0].len()), (Mnemonic::Call, 5));
        assert_eq!(behind[0].near_branch64(), SCALE as u64);
        assert!(
            behind.iter().any(|i| i.is_ip_rel_memory_operand() && i.ip_rel_memory_address() == AIMS_AT as u64),
            "{behind:?}"
        );
        let store = behind.last().unwrap();
        assert_eq!((store.ip() as usize, store.mnemonic(), store.len()), (MARGIN_AT, Mnemonic::Vmovss, 8));
        // The function takes and answers `xmm0`, and calls the tangent only.
        let whole = decode(SCALE, 0x2A);
        assert_eq!((whole[0].mnemonic(), whole.last().unwrap().mnemonic()), (Mnemonic::Sub, Mnemonic::Ret));
    }
}
