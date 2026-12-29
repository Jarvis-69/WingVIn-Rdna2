//! A thing just made counts as standing still for the sun's shadows.
//!
//! As the title hands an object's state to its drawable it stores the way the drawable came since the last time, packed
//! into 32 bits. The ray-traced sun shadows read it of whatever a ray hits: they smooth a shadow over time only where
//! what casts it stands still. A drawable just made, as at every change of its level of detail, has no old position:
//! its zeroes are taken off, and the way is its whole place on the map, thousands of metres in one frame. What stands
//! still is not handed over again, so the word stays, and the shadow of a fence or a palm goes without its smoothing,
//! as dots, for as long as the camera moves.
//!
//! The store now writes no way at all where the old position is all zeroes or where the way is 64 metres or more in one
//! frame, faster than anything the title moves. Every other way is stored as it was; registers and flags are left
//! alone.
//!
//! From MandyFR/mandy (8f69786b, 4f7986dd; GPL-3.0-or-later).

use pengvin_mod::Host;

/// `mov [rdi+0F4h], eax`: the way's store.
pub const WAY_AT: usize = 0x8_FBD8;
pub const WAY: [u8; 6] = [0x89, 0x87, 0xF4, 0x00, 0x00, 0x00];

/// Where the way begins to be 64 metres: its exponent is the top five bits, over 24, and its largest part has nine bits,
/// so an exponent of 22.
const FAR: u32 = 22 << 27;

/// What stands in for the store, called in its place: `eax` the way, `rdi` the drawable, `rsi` its old matrix, whose
/// place is four words from +0x30: three floats within a cell of 32 metres, then the numbers of the cell.
#[rustfmt::skip]
const STORE: [u8; 52] = {
    let far = FAR.to_le_bytes();
    [
        0x9C,                                       // pushfq
        0x3D, far[0], far[1], far[2], far[3],       // cmp eax, FAR
        0x73, 0x18,                                 // jae still
        0x83, 0x7E, 0x30, 0x00, 0x75, 0x1E,         // cmp dword [rsi+30h], 0; jne moved
        0x83, 0x7E, 0x34, 0x00, 0x75, 0x18,         // cmp dword [rsi+34h], 0; jne moved
        0x83, 0x7E, 0x38, 0x00, 0x75, 0x12,         // cmp dword [rsi+38h], 0; jne moved
        0x83, 0x7E, 0x3C, 0x00, 0x75, 0x0C,         // cmp dword [rsi+3Ch], 0; jne moved
        // still:
        0xC7, 0x87, 0xF4, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // mov dword [rdi+0F4h], 0
        0x9D, 0xC3,                                 // popfq; ret
        // moved:
        0x89, 0x87, 0xF4, 0x00, 0x00, 0x00,         // mov [rdi+0F4h], eax
        0x9D, 0xC3,                                 // popfq; ret
    ]
};

/// `call stub; nop` at `at`, or nothing when it is out of reach.
fn call(at: usize, stub: usize) -> Option<[u8; 6]> {
    let way = i32::try_from(stub as i64 - (at as i64 + 5)).ok()?;
    let [a, b, c, d] = way.to_le_bytes();
    Some([0xE8, a, b, c, d, 0x90])
}

/// Has the store replaced when the title starts.
pub fn place(host: &Host) -> Result<(), String> {
    let at = host.title_base() + WAY_AT;
    // SAFETY: whole code that names no address and is reached by the call below alone.
    let stub = unsafe { host.hooks().alloc_near_stub(&STORE) }.ok_or("no memory within reach of the title")?;
    let call = call(at, stub).ok_or("the memory found is out of reach")?;
    // SAFETY: one whole instruction (the host compares it) made a call of the stub, which does what it did but for the
    // cases above and changes no register and no flag.
    if !unsafe { host.hooks().stage_patch(at, &WAY, &call) } {
        return Err(format!("title+{WAY_AT:#x} is not the store this is for"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_copy;
    use iced_x86::{Decoder, DecoderOptions, Mnemonic, Register};

    /// The title's packing: a sign and eight bits for each part, one exponent for the three.
    fn pack(way: [f32; 3]) -> u32 {
        let most = way.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let exponent = if most == 0.0 { 0 } else { (most.log2().floor() as i32 + 16).clamp(0, 31) };
        way.iter().enumerate().fold((exponent as u32) << 27, |word, (i, v)| {
            let part = (v.abs() / 2f32.powi(exponent - 24)) as u32 & 0x1FE;
            word | (part | u32::from(*v < 0.0)) << (9 * i)
        })
    }

    /// The word the stub stores for a drawable that was at `old` and came `way`; what it must leave alone is left alone.
    fn stored(old: [i32; 4], way: u32) -> u32 {
        static CODE: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let code = *CODE.get_or_init(|| {
            let page = title_copy::reserve(0x1000);
            title_copy::commit(page, &STORE);
            page
        });
        let mut matrix = [0i32; 16];
        matrix[12..16].copy_from_slice(&old);
        let mut drawable = [0xAAAA_AAAAu32; 0x100 / 4];
        for flags in [0x202u64, 0x202 | 0x8D5] {
            let (mut a, mut after) = (u64::from(way) | 0x55 << 32, flags);
            let (mut old, mut it) = (matrix.as_ptr() as u64, drawable.as_mut_ptr() as u64);
            // SAFETY: the page's code reads the matrix, writes the drawable and returns.
            unsafe {
                std::arch::asm!(
                    "push {flags}", "popfq", "call {code}", "pushfq", "pop {flags}",
                    code = in(reg) code, flags = inout(reg) after,
                    inout("rax") a, inout("rsi") old, inout("rdi") it,
                );
            }
            assert_eq!((a, old, it), (u64::from(way) | 0x55 << 32, matrix.as_ptr() as u64, drawable.as_ptr() as u64));
            assert_eq!(after & 0x8D5, flags & 0x8D5, "the flags of a comparison");
        }
        assert!(drawable.iter().enumerate().all(|(i, v)| i == 0xF4 / 4 || *v == 0xAAAA_AAAA));
        drawable[0xF4 / 4]
    }

    #[test]
    fn a_first_place_is_no_way_and_real_ways_stay() {
        assert!(pack([0.0, -63.9, 1.0]) < FAR && pack([0.0, -64.0, 1.0]) >= FAR);
        // Just made, far from the middle of the map and near it; put elsewhere.
        let made = pack([-5332.0, 3505.0, 66.0]);
        assert_eq!([stored([0; 4], made), stored([0; 4], pack([12.0, -30.0, 5.0])), stored([12, 17, 66, 0x6D_FF59], made)], [0; 3]);
        // At rest, on foot, in a car, in a jet at 30 frames a second, just under the limit; one part of a place is enough,
        // the corner of a cell at the height of the sea too.
        for way in [[0.0f32; 3], [0.024, -0.05, 0.0], [1.5, 0.2, -0.01], [-10.0, 12.0, 3.0], [0.0, 63.0, -63.0]] {
            for old in [[12, 17, 66, 0x6D_FF59], [7, 0, 0, 0], [0, -7, 0, 0], [0, 0, 7, 0], [0, 0, 0, 0x1_0000]] {
                assert_eq!(stored(old, pack(way)), pack(way), "{way:?} from {old:?}");
            }
        }
    }

    #[test]
    fn the_call_reaches_the_stub() {
        for (at, stub) in [(0x1_4008_FBD8, 0x1_3FF0_0000), (0x1_4008_FBD8, 0x1_4B07_0000)] {
            let code = call(at, stub).unwrap();
            let i = Decoder::with_ip(64, &code, at as u64, DecoderOptions::NONE).decode();
            assert_eq!((i.mnemonic(), i.len(), i.near_branch64()), (Mnemonic::Call, 5, stub as u64));
            assert_eq!(code[5], 0x90);
        }
        assert_eq!(call(0x1_4008_FBD8, 0x2_4008_FBD8), None);
    }

    /// The store is the title's: of `eax`, in the drawable, right after the old matrix was read through `rsi`.
    #[test]
    fn the_store_is_the_titles() {
        let Some(title) = title_copy::read() else { return };
        assert_eq!(title[WAY_AT..WAY_AT + 6], WAY);
        let i = Decoder::with_ip(64, &WAY, 0, DecoderOptions::NONE).decode();
        assert_eq!((i.mnemonic(), i.len(), i.op1_register()), (Mnemonic::Mov, WAY.len(), Register::EAX));
        assert_eq!((i.memory_base(), i.memory_displacement64()), (Register::RDI, 0xF4));
        // vmovdqa xmm0, [rsi+30h], and nothing writes `rsi` or `rdi` from there to the store.
        const OLD_AT: usize = 0x8_FADB;
        let between = Decoder::with_ip(64, &title[OLD_AT..WAY_AT], OLD_AT as u64, DecoderOptions::NONE);
        let mut info = iced_x86::InstructionInfoFactory::new();
        for (n, i) in between.into_iter().enumerate() {
            if n == 0 {
                assert_eq!((i.mnemonic(), i.memory_base(), i.memory_displacement64()), (Mnemonic::Vmovdqa, Register::RSI, 0x30));
            }
            assert!(!i.is_call_near() && !i.is_call_near_indirect(), "{i}");
            for used in info.info(&i).used_registers() {
                let writes = !matches!(used.access(), iced_x86::OpAccess::Read | iced_x86::OpAccess::CondRead | iced_x86::OpAccess::NoMemAccess);
                assert!(!(writes && matches!(used.register().full_register(), Register::RSI | Register::RDI)), "{i}");
            }
        }
    }
}
