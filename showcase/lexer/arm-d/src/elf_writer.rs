//! Untrusted ELF serializer. The independent reader shares no layouts or helpers.
// @ref LLP 0002.003#37-linux-on-arm64 — wrap the unchanged proved extent in ELF
use crate::manifest::Manifest;

// [observed] System V gABI chapters 2, 3, 5 and AAELF64 §§5.2, 5.6.5;
// primary-source links and the supported deployment profile are in README.md.
pub fn object(image: &Manifest) -> Result<Vec<u8>, String> {
    image.validate()?;
    let bytes = image.bytes();
    let mut strings = vec![0];
    let mut name = |s: &str| {
        let at = strings.len() as u32;
        strings.extend_from_slice(s.as_bytes());
        strings.push(0);
        at
    };
    let start_name = name(&image.symbol);
    let end_name = name(&format!("{}_end", image.symbol));
    let mut mappings = Vec::new();
    for (i, code) in image.code_bitmap.iter().enumerate() {
        if i == 0 || *code != image.code_bitmap[i - 1] {
            mappings.push((name(if *code { "$x" } else { "$d" }), i * 4));
        }
    }
    let mut out = vec![0; 64];
    out.extend_from_slice(&bytes);
    while !out.len().is_multiple_of(8) {
        out.push(0);
    }
    let symoff = out.len();
    // Null symbol, local mapping symbols, then the two global extent symbols.
    out.extend_from_slice(&[0; 24]);
    for (string, offset) in &mappings {
        symbol(&mut out, *string, 0, 1, *offset, 0);
    }
    symbol(&mut out, start_name, 0x11, 1, 0, bytes.len());
    symbol(&mut out, end_name, 0x10, 1, bytes.len(), 0);
    let symsize = out.len() - symoff;
    let stroff = out.len();
    out.extend_from_slice(&strings);
    let shstroff = out.len();
    let shstrings = b"\0.laser_image\0.symtab\0.strtab\0.shstrtab\0.note.GNU-stack\0";
    out.extend_from_slice(shstrings);
    while !out.len().is_multiple_of(8) {
        out.push(0);
    }
    let shoff = out.len();
    out.extend_from_slice(&[0; 64]);
    section(&mut out, 1, 1, 6, 64, bytes.len(), 0, 0, 4, 0);
    section(
        &mut out,
        14,
        2,
        0,
        symoff,
        symsize,
        3,
        1 + mappings.len(),
        8,
        24,
    );
    section(&mut out, 22, 3, 0, stroff, strings.len(), 0, 0, 1, 0);
    section(&mut out, 30, 3, 0, shstroff, shstrings.len(), 0, 0, 1, 0);
    // Explicitly request a non-executable process stack; not an allocated section.
    section(&mut out, 40, 1, 0, 0, 0, 0, 0, 1, 0);
    out[..16].copy_from_slice(b"\x7fELF\x02\x01\x01\0\0\0\0\0\0\0\0\0");
    out[16..18].copy_from_slice(&1u16.to_le_bytes()); // ET_REL
    out[18..20].copy_from_slice(&183u16.to_le_bytes()); // EM_AARCH64
    out[20..24].copy_from_slice(&1u32.to_le_bytes());
    out[40..48].copy_from_slice(&(shoff as u64).to_le_bytes());
    for (at, value) in [(52, 64u16), (58, 64), (60, 6), (62, 4)] {
        out[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }
    Ok(out)
}

fn symbol(out: &mut Vec<u8>, name: u32, info: u8, section: u16, value: usize, size: usize) {
    out.extend_from_slice(&name.to_le_bytes());
    out.extend_from_slice(&[info, 0]);
    out.extend_from_slice(&section.to_le_bytes());
    out.extend_from_slice(&(value as u64).to_le_bytes());
    out.extend_from_slice(&(size as u64).to_le_bytes());
}

#[allow(clippy::too_many_arguments)]
fn section(
    out: &mut Vec<u8>,
    name: u32,
    kind: u32,
    flags: u64,
    offset: usize,
    size: usize,
    link: usize,
    info: usize,
    align: u64,
    entry_size: u64,
) {
    out.extend_from_slice(&name.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    for value in [flags, 0, offset as u64, size as u64] {
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&(link as u32).to_le_bytes());
    out.extend_from_slice(&(info as u32).to_le_bytes());
    out.extend_from_slice(&align.to_le_bytes());
    out.extend_from_slice(&entry_size.to_le_bytes());
}
