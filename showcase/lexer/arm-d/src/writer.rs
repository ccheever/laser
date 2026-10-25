//! Untrusted serializer; the extractor deliberately imports nothing from here.
// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — serialization is outside the theorem
use crate::manifest::Manifest;

// [observed] Layouts: ${SDKROOT}/usr/include/mach-o/{loader,nlist}.h;
// full installed SDK paths and struct names are recorded in README.md.
pub fn object(image: &Manifest) -> Result<Vec<u8>, String> {
    image.validate()?;
    let bytes = image.bytes();
    let size = u32::try_from(bytes.len()).map_err(|_| "image exceeds Mach-O u32 offsets")?;
    let data_offset = 32u32 + 152 + 24;
    let sym_offset = data_offset.checked_add(size).ok_or("object too large")?;
    let str_offset = sym_offset.checked_add(32).ok_or("object too large")?;
    let mut strings = vec![0];
    strings.extend_from_slice(format!("_{}\0", image.symbol).as_bytes());
    let end_name = u32::try_from(strings.len()).map_err(|_| "symbol too long")?;
    strings.extend_from_slice(format!("_{}_end\0", image.symbol).as_bytes());
    let str_size = u32::try_from(strings.len()).map_err(|_| "symbol too long")?;
    str_offset.checked_add(str_size).ok_or("object too large")?;
    let mut out = Vec::new();
    let u32s = |out: &mut Vec<u8>, values: &[u32]| {
        for x in values {
            out.extend_from_slice(&x.to_le_bytes());
        }
    };
    let u64s = |out: &mut Vec<u8>, values: &[u64]| {
        for x in values {
            out.extend_from_slice(&x.to_le_bytes());
        }
    };
    let name = |out: &mut Vec<u8>, s: &str| {
        let mut n = [0; 16];
        n[..s.len()].copy_from_slice(s.as_bytes());
        out.extend_from_slice(&n);
    };
    u32s(&mut out, &[0xfeedfacf, 0x0100000c, 0, 1, 2, 176, 0, 0]);
    u32s(&mut out, &[0x19, 152]);
    name(&mut out, ""); // MH_OBJECT uses one unnamed segment.
    u64s(
        &mut out,
        &[0, u64::from(size), u64::from(data_offset), u64::from(size)],
    );
    u32s(&mut out, &[7, 5, 1, 0]);
    name(&mut out, "__text");
    name(&mut out, "__TEXT");
    u64s(&mut out, &[0, u64::from(size)]);
    // S_ATTR_SOME_INSTRUCTIONS, never S_ATTR_PURE_INSTRUCTIONS: pools are data.
    u32s(&mut out, &[data_offset, 2, 0, 0, 0x400, 0, 0, 0]);
    u32s(&mut out, &[2, 24, sym_offset, 2, str_offset, str_size]);
    out.extend_from_slice(&bytes);
    for (string, value) in [(1, 0), (end_name, u64::from(size))] {
        u32s(&mut out, &[string]);
        out.extend_from_slice(&[0x0f, 1, 0, 0]); // N_SECT | N_EXT, section 1.
        u64s(&mut out, &[value]);
    }
    out.extend_from_slice(&strings);
    Ok(out)
}
