// Only the standalone bindings crate needs this intrinsic. The overlay
// still compiles with the workspace toolchain and unchanged Cargo flags.
#![feature(const_eval_select, core_intrinsics)]
#![allow(internal_features)]
include!(env!("K_BINDINGS"));

#[inline(always)]
pub const fn named(bytes: &[u8], constant: u64) -> u64 {
    const fn known(_: &[u8], value: u64) -> u64 {
        value
    }
    fn dynamic(bytes: &[u8], _: u64) -> u64 {
        name_hash(bytes)
    }
    core::intrinsics::const_eval_select((bytes, constant), known, dynamic)
}

#[inline(always)]
pub const fn mode_bank(material: u32, constant: u32) -> u32 {
    const fn known(_: u32, value: u32) -> u32 {
        value
    }
    fn dynamic(material: u32, _: u32) -> u32 {
        ga_mode_bank(material).unwrap()
    }
    core::intrinsics::const_eval_select((material, constant), known, dynamic)
}

/// K hashes a name in parts split at character boundaries, so no name
/// length is held in 32 bits.
pub fn name_hash(bytes: &[u8]) -> u64 {
    let mut hash = ga_named(&[]).unwrap();
    for part in name_parts(bytes) {
        hash = ga_named_part(hash, part).unwrap();
    }
    hash
}
pub fn name_parts(mut rest: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let mut n = rest.len().min(1 << 30);
        while n < rest.len() && rest[n] & 0xc0 == 0x80 {
            n -= 1;
        }
        let (part, tail) = rest.split_at(n);
        rest = tail;
        Some(part)
    })
}
