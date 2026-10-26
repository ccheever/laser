// @ref LLP 0002.003#37-linux-on-arm64 — byte-level ELF acceptance tests run on macOS too
use crate::{digest::sha256, elf_extractor, elf_writer, manifest::Manifest};

fn fixture() -> (Manifest, Vec<u8>) {
    let m = Manifest::parse(include_str!("../image/standin/lexer-image.json")).unwrap();
    let literal = m
        .check_literal(include_str!("../image/standin/lexer-image.words"))
        .unwrap();
    (m, literal)
}
fn put16(b: &mut [u8], at: usize, v: u16) {
    b[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
fn put32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}
fn put64(b: &mut [u8], at: usize, v: u64) {
    b[at..at + 8].copy_from_slice(&v.to_le_bytes());
}
fn get64(b: &[u8], at: usize) -> usize {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize
}
fn rejected(bytes: &[u8], m: &Manifest, literal: &[u8], reason: &str) {
    match elf_extractor::extract(bytes, m, literal) {
        Ok(_) => panic!("unexpected ELF acceptance; expected {reason}"),
        Err(e) => assert!(e.contains(reason), "{e}; expected {reason}"),
    }
}

// Construct program headers and placement independently in the test, without
// a host ELF linker. ELF writer objects themselves never have PT_LOAD entries.
fn executable(m: &Manifest, dynamic: bool) -> Vec<u8> {
    let object = elf_writer::object(m).unwrap();
    let mut out = object[..64].to_vec();
    out.resize(64 + 3 * 56, 0);
    out.extend_from_slice(&object[64..]);
    let shoff = get64(&object, 40) + 168;
    put64(&mut out, 40, shoff as u64);
    put16(&mut out, 16, if dynamic { 3 } else { 2 });
    put64(&mut out, 32, 64);
    put16(&mut out, 54, 56);
    put16(&mut out, 56, 3);
    for i in 1..6 {
        let s = shoff + i * 64;
        let offset = get64(&out, s + 24);
        if offset != 0 {
            put64(&mut out, s + 24, (offset + 168) as u64);
        }
    }
    let image_address = 0x400000 + get64(&out, shoff + 64 + 24);
    put64(&mut out, shoff + 64 + 16, image_address as u64);
    put64(&mut out, 24, (image_address + m.entry_offset) as u64);
    let sym = get64(&out, shoff + 128 + 24);
    let symsize = get64(&out, shoff + 128 + 32);
    for i in 1..symsize / 24 {
        let o = sym + i * 24 + 8;
        let value = get64(&out, o);
        put64(&mut out, o, (value + image_address) as u64);
    }
    if dynamic {
        out.resize(out.len() + 64, 0);
        put16(&mut out, 60, 7);
    }
    let rx_size = out.len();
    let data = out.len().div_ceil(65536) * 65536;
    out.resize(data + 512, 0);
    program(&mut out, 64, 1, 5, 0, 0x400000, rx_size, 65536);
    program(&mut out, 120, 1, 6, data, 0x600000, 512, 65536);
    if dynamic {
        program(&mut out, 176, 2, 6, data + 64, 0x600040, 64, 8);
        // Repurpose the otherwise-empty GNU-stack section for a RELA table.
        relocation_section(&mut out, shoff + 5 * 64, data, 0);
        let s = shoff + 6 * 64;
        put32(&mut out, s + 4, 6); // SHT_DYNAMIC
        put64(&mut out, s + 8, 3);
        put64(&mut out, s + 16, 0x600040);
        put64(&mut out, s + 24, (data + 64) as u64);
        put64(&mut out, s + 32, 64);
        put64(&mut out, s + 48, 8);
        put64(&mut out, s + 56, 16);
        put64(&mut out, data, 0x600100);
        put64(&mut out, data + 8, 1027); // R_AARCH64_RELATIVE
        for (i, (tag, value)) in [(7, 0x600000), (8, 24), (9, 24)].iter().enumerate() {
            put64(&mut out, data + 64 + i * 16, *tag);
            put64(&mut out, data + 72 + i * 16, *value);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn program(
    out: &mut [u8],
    at: usize,
    kind: u32,
    flags: u32,
    file: usize,
    addr: u64,
    size: usize,
    align: u64,
) {
    put32(out, at, kind);
    put32(out, at + 4, flags);
    put64(out, at + 8, file as u64);
    put64(out, at + 16, addr);
    put64(out, at + 32, size as u64);
    put64(out, at + 40, size as u64);
    put64(out, at + 48, align);
}
fn relocation_section(out: &mut [u8], at: usize, file: usize, info: u32) {
    out[at..at + 64].fill(0);
    put32(out, at + 4, 4);
    put64(out, at + 24, file as u64);
    put64(out, at + 32, 24);
    put32(out, at + 40, 2);
    put32(out, at + 44, info);
    put64(out, at + 48, 8);
    put64(out, at + 56, 24);
}

fn extra_dynamic_tag(bytes: &mut [u8], tag: u64, value: u64) {
    let data = get64(bytes, 120 + 8);
    let shoff = get64(bytes, 40);
    put64(bytes, data + 112, tag);
    put64(bytes, data + 120, value);
    put64(bytes, 176 + 32, 80);
    put64(bytes, 176 + 40, 80);
    put64(bytes, shoff + 6 * 64 + 32, 80);
}

// Byte-disjoint, congruent file/VA extents still map the image's final page.
// Keep the literal bytes intact: loaded-byte equality cannot detect this remap.
fn image_tail_segment(m: &Manifest, kind: u32, flags: u32) -> Vec<u8> {
    let mut bytes = executable(m, false);
    let shoff = get64(&bytes, 40);
    let image_file = get64(&bytes, shoff + 64 + 24);
    let image_addr = get64(&bytes, shoff + 64 + 16);
    let image_size = get64(&bytes, shoff + 64 + 32);
    let end = image_file + image_size;
    assert_eq!(&bytes[image_file..end], m.bytes());
    for page in [4096, 16384, 65536] {
        assert_eq!(
            (image_addr + image_size - 1) / page,
            (image_addr + image_size) / page
        );
    }
    put64(&mut bytes, 64 + 32, end as u64);
    put64(&mut bytes, 64 + 40, end as u64);
    program(
        &mut bytes,
        120,
        kind,
        flags,
        end,
        (image_addr + image_size) as u64,
        16,
        65536,
    );
    bytes
}

#[test]
fn elf_byte_disjoint_rw_load_cannot_remap_final_image_page() {
    let (m, literal) = fixture();
    let real = Manifest::parse(include_str!("../image/lexer-image.json")).unwrap();
    for (m, literal) in [(m, literal), (real.clone(), real.bytes())] {
        let bytes = image_tail_segment(&m, 1, 6);
        rejected(&bytes, &m, &literal, "overlapping ELF PT_LOAD page ranges");
    }
}

#[test]
fn elf_byte_disjoint_rwx_load_cannot_remap_final_image_page() {
    let (m, literal) = fixture();
    let real = Manifest::parse(include_str!("../image/lexer-image.json")).unwrap();
    for (m, literal) in [(m, literal), (real.clone(), real.bytes())] {
        let bytes = image_tail_segment(&m, 1, 7);
        rejected(&bytes, &m, &literal, "overlapping ELF PT_LOAD page ranges");
    }
}

#[test]
fn elf_every_other_segment_kind_is_excluded_from_image_pages() {
    let (m, literal) = fixture();
    for kind in [
        0, 2, 4, 6, 7, 0x6474e550, 0x6474e551, 0x6474e552, 0x6474e553,
    ] {
        let bytes = image_tail_segment(&m, kind, 4);
        rejected(&bytes, &m, &literal, "segment overlaps image pages");
    }
    // RX and R loads are excluded as well; header order does not grant an exemption.
    for flags in [4, 5] {
        let mut bytes = image_tail_segment(&m, 1, flags);
        for i in 0..56 {
            bytes.swap(64 + i, 120 + i);
        }
        rejected(&bytes, &m, &literal, "overlapping ELF PT_LOAD page ranges");
    }
}

#[test]
fn elf_64k_page_boundary_is_exclusive_and_smaller_page_gaps_are_rejected() {
    let (m, literal) = fixture();
    for gap in [4096, 16384, 65536] {
        let mut bytes = image_tail_segment(&m, 1, 6);
        program(
            &mut bytes,
            120,
            1,
            6,
            gap,
            (0x400000 + gap) as u64,
            16,
            65536,
        );
        if gap == 65536 {
            elf_extractor::extract_executable(&bytes, &m, &literal).unwrap();
        } else {
            rejected(&bytes, &m, &literal, "overlapping ELF PT_LOAD page ranges");
        }
    }
}

#[test]
fn elf_load_requires_both_page_and_declared_alignment_congruence() {
    let (m, literal) = fixture();
    let bytes = executable(&m, false);
    // A small (or absent) p_align must not bypass deployment-page congruence.
    for align in [0, 1, 4096, 16384] {
        let mut changed = bytes.clone();
        put64(&mut changed, 120 + 48, align);
        elf_extractor::extract_executable(&changed, &m, &literal).unwrap();
        put64(&mut changed, 120 + 16, 0x604000);
        rejected(&changed, &m, &literal, "64 KiB page alignment");
    }
    // Matching 64K remainders is insufficient when p_align is larger.
    let mut changed = bytes.clone();
    put64(&mut changed, 120 + 48, 131072);
    rejected(&changed, &m, &literal, "segment size/alignment");
    // Rounding an otherwise bounded extent must also check for overflow.
    let mut changed = bytes;
    put64(&mut changed, 120 + 8, 65520);
    put64(&mut changed, 120 + 16, u64::MAX - 15);
    put64(&mut changed, 120 + 32, 1);
    put64(&mut changed, 120 + 40, 1);
    rejected(&changed, &m, &literal, "ELF offset overflow");
}

#[test]
fn elf_all_selectable_images_round_trip() {
    for text in [
        include_str!("../image/lexer-image.json"),
        include_str!("../image/s4homes/lexer-image.json"),
        include_str!("../image/s4recipe/lexer-image.json"),
        include_str!("../image/s4v2/lexer-image.json"),
        include_str!("../image/s4lite/lexer-image.json"),
    ] {
        let m = Manifest::parse(text).unwrap();
        let literal = m.bytes();
        for bytes in [
            elf_writer::object(&m).unwrap(),
            executable(&m, false),
            executable(&m, true),
        ] {
            let got = elf_extractor::extract(&bytes, &m, &literal).unwrap();
            assert_eq!(got.bytes, literal);
            assert_eq!(sha256(&got.bytes), m.words_sha256);
            assert_eq!(got.entry_address - got.virtual_address, m.entry_offset);
            for at in [0, m.pools[0].offset, literal.len() - 1] {
                let mut changed = bytes.clone();
                changed[got.file_range.start + at] ^= 1;
                rejected(&changed, &m, &literal, "image byte");
            }
        }
    }
}

#[test]
fn elf_object_layout_mapping_symbols_and_every_byte() {
    let (m, literal) = fixture();
    let bytes = elf_writer::object(&m).unwrap();
    assert_eq!(&bytes[..7], b"\x7fELF\x02\x01\x01");
    assert_eq!(bytes[16], 1);
    assert_eq!(bytes[18], 183);
    let shoff = get64(&bytes, 40);
    let sym = get64(&bytes, shoff + 128 + 24);
    let strings = get64(&bytes, shoff + 192 + 24);
    let sym_name = |i: usize| {
        let o = sym + i * 24;
        let name = u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()) as usize;
        let tail = &bytes[strings + name..];
        tail[..tail.iter().position(|b| *b == 0).unwrap()].to_vec()
    };
    assert_eq!(sym_name(1), b"$x");
    assert_eq!(sym_name(2), b"$d");
    assert_eq!(get64(&bytes, sym + 2 * 24 + 8), 16);
    assert_eq!(get64(&bytes, shoff + 64 + 8), 6);
    // One allocated section, no relocation sections, no executable stack note.
    for i in 2..6 {
        assert_eq!(get64(&bytes, shoff + i * 64 + 8), 0);
    }
    let got = elf_extractor::extract(&bytes, &m, &literal).unwrap();
    assert!(elf_extractor::extract_executable(&bytes, &m, &literal).is_err());
    for at in got.file_range {
        let mut changed = bytes.clone();
        changed[at] ^= 1;
        rejected(&changed, &m, &literal, "image byte");
    }
    for end in 0..bytes.len() {
        assert!(
            elf_extractor::extract(&bytes[..end], &m, &literal).is_err(),
            "truncation {end}"
        );
    }
    let mut bad = bytes.clone();
    let reloc = bad.len();
    bad.extend_from_slice(&[0; 24]);
    relocation_section(&mut bad, shoff + 5 * 64, reloc, 1);
    rejected(&bad, &m, &literal, "relocations target image");
}

#[test]
fn elf_executable_segment_protection_mapping_and_bounds() {
    let (m, literal) = fixture();
    let bytes = executable(&m, false);
    let shoff = get64(&bytes, 40);
    elf_extractor::extract(&bytes, &m, &literal).unwrap();
    for flags in [0, 1, 4, 6, 7] {
        let mut changed = bytes.clone();
        put32(&mut changed, 68, flags);
        rejected(&changed, &m, &literal, "RX non-writable");
    }
    for (at, value) in [
        (32, u64::MAX),
        (40, u64::MAX),
        (64 + 32, u64::MAX),
        (64 + 40, u64::MAX),
        (shoff + 64 + 16, u64::MAX),
        (shoff + 64 + 24, u64::MAX),
        (shoff + 64 + 32, u64::MAX),
    ] {
        let mut changed = bytes.clone();
        put64(&mut changed, at, value);
        assert!(
            elf_extractor::extract(&changed, &m, &literal).is_err(),
            "offset {at}"
        );
    }
    let mut changed = bytes.clone();
    put64(&mut changed, 64 + 16, 0x400004);
    rejected(&changed, &m, &literal, "alignment");
    let mut changed = bytes.clone();
    put64(&mut changed, shoff + 64 + 8, 7);
    rejected(&changed, &m, &literal, "section type/flags");
    let mut changed = bytes.clone();
    put64(&mut changed, 120 + 16, 0x400000);
    rejected(&changed, &m, &literal, "overlapping ELF PT_LOAD");
    let mut changed = bytes.clone();
    put32(&mut changed, 176, 3);
    rejected(&changed, &m, &literal, "PT_INTERP");
    let mut changed = bytes.clone();
    put16(&mut changed, 60, 0);
    rejected(&changed, &m, &literal, "section table");
    for end in 0..bytes.len() {
        assert!(
            elf_extractor::extract(&bytes[..end], &m, &literal).is_err(),
            "truncation {end}"
        );
    }
}

#[test]
fn elf_section_and_dynamic_relocation_destinations_checked_independently() {
    let (m, literal) = fixture();
    let bytes = executable(&m, true);
    let got = elf_extractor::extract(&bytes, &m, &literal).unwrap();
    let data = get64(&bytes, 120 + 8);
    let shoff = get64(&bytes, 40);
    for at in [
        got.virtual_address - 1,
        got.virtual_address,
        got.virtual_address + 16,
        got.virtual_address + literal.len() - 1,
    ] {
        for hide_section in [false, true] {
            let mut changed = bytes.clone();
            if hide_section {
                put32(&mut changed, shoff + 5 * 64 + 4, 1);
            }
            put64(&mut changed, data, at as u64);
            rejected(&changed, &m, &literal, "relocation destination");
        }
    }
    let mut changed = bytes.clone();
    put32(&mut changed, shoff + 5 * 64 + 44, 1);
    rejected(&changed, &m, &literal, "relocations target image");
    let mut changed = bytes.clone();
    put64(&mut changed, data, got.virtual_address as u64);
    put64(&mut changed, data + 8, 0); // Even a NONE record cannot name image bytes.
    rejected(&changed, &m, &literal, "relocation destination");
    // With no PT_DYNAMIC, section relocation scanning still catches the write.
    let mut changed = executable(&m, false);
    relocation_section(&mut changed, shoff + 5 * 64, data, 0);
    put64(&mut changed, data, got.virtual_address as u64);
    put64(&mut changed, data + 8, 257);
    rejected(&changed, &m, &literal, "relocation destination");
    let mut changed = bytes.clone();
    put64(&mut changed, data, 0x6001fc); // An 8-byte write straddles the RW segment end.
    rejected(&changed, &m, &literal, "relocation destination");
    for ty in [1024, 65535] {
        // COPY and unknown fixup widths fail closed.
        let mut changed = bytes.clone();
        put64(&mut changed, data + 8, ty);
        rejected(&changed, &m, &literal, "unsupported ELF relocation");
    }
}

#[test]
fn elf_unknown_dynamic_encodings_and_malformed_tables_fail_closed() {
    let (m, literal) = fixture();
    let bytes = executable(&m, true);
    let data = get64(&bytes, 120 + 8);
    let shoff = get64(&bytes, 40);
    for tag in [1, 17, 18, 19, 22, 35, 36, 37, 0x6000000f, 0x70000000] {
        let mut changed = bytes.clone();
        put64(&mut changed, data + 64, tag);
        rejected(&changed, &m, &literal, "unsupported ELF dynamic tag");
    }
    for kind in [9, 19, 0x60000001, 0x60000002, 0x6fffff00, 0x70000004] {
        let mut changed = bytes.clone();
        put32(&mut changed, shoff + 5 * 64 + 4, kind);
        rejected(&changed, &m, &literal, "REL/RELR/packed");
    }
    let mut changed = bytes.clone();
    put64(&mut changed, data + 72, 0x400000 - 1);
    rejected(&changed, &m, &literal, "outside file-backed PT_LOAD");
    let mut changed = bytes.clone();
    put64(&mut changed, data + 104, 16);
    rejected(&changed, &m, &literal, "DT_RELAENT");
    let mut changed = bytes.clone();
    put64(&mut changed, data + 80, 7);
    rejected(&changed, &m, &literal, "duplicate ELF dynamic tag");
    let mut changed = bytes.clone();
    put32(&mut changed, 176, 0);
    rejected(&changed, &m, &literal, "dynamic segment/section mismatch");
    let mut changed = bytes.clone();
    put64(&mut changed, shoff + 6 * 64 + 24, (data + 80) as u64);
    rejected(&changed, &m, &literal, "invalid ELF PT_DYNAMIC mapping");
}

#[test]
fn elf_dynamic_relative_count_cannot_escape_or_reinterpret_table() {
    let (m, literal) = fixture();
    let bytes = executable(&m, true);
    let data = get64(&bytes, 120 + 8);
    let mut changed = bytes.clone();
    extra_dynamic_tag(&mut changed, 0x6ffffff9, 1);
    elf_extractor::extract_executable(&changed, &m, &literal).unwrap();
    extra_dynamic_tag(&mut changed, 0x6ffffff9, 2);
    rejected(&changed, &m, &literal, "DT_RELACOUNT exceeds");
    extra_dynamic_tag(&mut changed, 0x6ffffff9, 1);
    put64(&mut changed, data + 8, 257);
    rejected(&changed, &m, &literal, "prefix is not symbol-free RELATIVE");
    extra_dynamic_tag(&mut changed, 0x6ffffffa, 1);
    rejected(&changed, &m, &literal, "unsupported ELF dynamic tag");
    extra_dynamic_tag(&mut changed, 30, 4);
    rejected(&changed, &m, &literal, "text relocations forbidden");
}

#[test]
fn elf_extent_symbols_entry_and_manifest_are_bound() {
    let (mut m, literal) = fixture();
    m.entry_offset = 4;
    for bytes in [elf_writer::object(&m).unwrap(), executable(&m, true)] {
        let got = elf_extractor::extract(&bytes, &m, &literal).unwrap();
        assert_eq!(got.entry_address - got.virtual_address, 4);
        let shoff = get64(&bytes, 40);
        let sym = get64(&bytes, shoff + 128 + 24);
        // The fixture has null, $x, $d, start, end.
        for (at, value) in [
            (sym + 3 * 24 + 8, 4),
            (sym + 4 * 24 + 8, 4),
            (sym + 3 * 24 + 16, 4),
        ] {
            let mut changed = bytes.clone();
            put64(&mut changed, at, value);
            assert!(elf_extractor::extract(&changed, &m, &literal).is_err());
        }
        let mut changed = bytes.clone();
        changed[sym + 3 * 24 + 4] = 1; // Local rather than global.
        rejected(&changed, &m, &literal, "global image symbol");
        let mut wrong_literal = literal.clone();
        wrong_literal[0] ^= 1;
        rejected(&bytes, &m, &wrong_literal, "differs from literal");
    }
}

#[test]
fn elf_byte_mutations_never_panic() {
    let (m, literal) = fixture();
    for bytes in [elf_writer::object(&m).unwrap(), executable(&m, true)] {
        for i in 0..bytes.len() {
            let mut changed = bytes.clone();
            changed[i] ^= 0xff;
            assert!(
                std::panic::catch_unwind(|| elf_extractor::extract(&changed, &m, &literal)).is_ok(),
                "ELF parser panicked at {i}"
            );
        }
    }
}
