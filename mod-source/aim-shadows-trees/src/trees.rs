//! A tree goes over from its flat picture to its model across 10 m, not 5.
//!
//! `CS_Tree_BatchCull` fades each tree between the two over a band whose length the title copies from `[r15+334h]` at
//! `title+0x35A40D8`, for trees alone (drawable types 6 and 1Bh). It is 5 m: at 20 m/s the change is over in a quarter
//! of a second, a handful of pictures, and looks like a jump though both sides add up to one all along.
//!
//! That one load now takes a number the title has among its own constants, 10.0. The shared 5 m of the other things and
//! the masks of the levels of detail stay as they are. A tree in the band is drawn both ways, and the band is wider:
//! that is what this can cost.
//!
//! From recompdev/tequila (`tree_fade.rs`, ab869c2b5, Marc Mas; GPL-3.0-or-later).

use pengvin_mod::Host;

/// `vmovss xmm0, dword ptr [r15+334h]`: the length of a tree's band.
pub const LOAD_AT: usize = 0x35A_40D8;
pub const LOAD: [u8; 9] = [0xC4, 0xC1, 0x7A, 0x10, 0x87, 0x34, 0x03, 0x00, 0x00];

/// The new length in metres, and where the title's constants have it.
const METRES: f32 = 10.0;
const METRES_AT: usize = 0x615_9BD0;

/// `vmovss xmm0, dword ptr [rip+..]` of [`METRES_AT`], in place of [`LOAD`]; a `nop` fills the ninth byte.
const FROM_CONSTANT: [u8; 9] = {
    let way = ((METRES_AT - (LOAD_AT + 8)) as u32).to_le_bytes();
    [0xC5, 0xFA, 0x10, 0x05, way[0], way[1], way[2], way[3], 0x90]
};

/// Has the load replaced when the title starts.
pub fn place(host: &Host) -> Result<(), String> {
    let base = host.title_base();
    let mut constant = [0; 4];
    if !host.memory().read(base + METRES_AT, &mut constant) || constant != METRES.to_le_bytes() {
        return Err(format!("title+{METRES_AT:#x} is not {METRES}"));
    }
    // SAFETY: a whole instruction (the host compares it) made another that writes the same register from readable memory
    // of the image; both leave the flags.
    if !unsafe { host.hooks().stage_patch(base + LOAD_AT, &LOAD, &FROM_CONSTANT) } {
        return Err(format!("title+{LOAD_AT:#x} is not the load this is for"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_copy;
    use iced_x86::{Decoder, DecoderOptions, Instruction, Mnemonic, Register};

    fn one(code: &[u8]) -> Instruction {
        Decoder::with_ip(64, code, LOAD_AT as u64, DecoderOptions::NONE).decode()
    }

    /// The same register from another place, in the same nine bytes.
    #[test]
    fn the_load_takes_the_constant() {
        let was = one(&LOAD);
        assert_eq!((was.mnemonic(), was.op0_register(), was.len()), (Mnemonic::Vmovss, Register::XMM0, 9));
        assert_eq!((was.memory_base(), was.memory_displacement64()), (Register::R15, 0x334));
        let now = one(&FROM_CONSTANT);
        assert_eq!((now.mnemonic(), now.op0_register(), now.len()), (Mnemonic::Vmovss, Register::XMM0, 8));
        assert!(now.is_ip_rel_memory_operand());
        assert_eq!(now.ip_rel_memory_address(), METRES_AT as u64);
        // What Tequila has written out.
        assert_eq!(FROM_CONSTANT, [0xC5, 0xFA, 0x10, 0x05, 0xF0, 0x5A, 0xBB, 0x02, 0x90]);
    }

    #[test]
    fn the_load_and_the_constant_are_the_titles() {
        let Some(title) = title_copy::read() else { return };
        assert_eq!(title[LOAD_AT..LOAD_AT + 9], LOAD);
        assert_eq!(title[METRES_AT..METRES_AT + 4], METRES.to_le_bytes());
    }
}
