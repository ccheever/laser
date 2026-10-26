//! Independent, bounds-checked ELF reader; imports no writer or layout helpers.
// @ref LLP 0002.003#37-linux-on-arm64 — authenticate the ELF file before calling its loaded extent
use crate::manifest::Manifest;
use std::{collections::BTreeMap, ops::Range};

// [observed] System V gABI chapters 2, 3, 5–8 and AAELF64 §§5.2, 5.7.15.
// See README.md for primary sources and deliberately unsupported ELF features.
// @ref LLP 0002.003#37-linux-on-arm64 — conservatively cover 4K/16K/64K Linux mappings
const LINUX_PAGE_SIZE: usize = 65536;

struct Read<'a>(&'a [u8]);
fn add(a: usize, b: usize) -> Result<usize, String> {
    a.checked_add(b).ok_or_else(|| "ELF offset overflow".into())
}
fn mul(a: usize, b: usize) -> Result<usize, String> {
    a.checked_mul(b).ok_or_else(|| "ELF size overflow".into())
}
fn host(x: u64) -> Result<usize, String> {
    usize::try_from(x).map_err(|_| "ELF offset exceeds host size".into())
}
impl<'a> Read<'a> {
    fn bytes(&self, at: usize, size: usize) -> Result<&'a [u8], String> {
        self.0
            .get(at..add(at, size)?)
            .ok_or_else(|| format!("truncated ELF at {at}+{size}"))
    }
    fn u16(&self, at: usize) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.bytes(at, 2)?.try_into().unwrap()))
    }
    fn u32(&self, at: usize) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.bytes(at, 4)?.try_into().unwrap()))
    }
    fn u64(&self, at: usize) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.bytes(at, 8)?.try_into().unwrap()))
    }
    fn size(&self, at: usize) -> Result<usize, String> {
        host(self.u64(at)?)
    }
    fn string(&self, at: usize) -> Result<&'a [u8], String> {
        let tail = self.0.get(at..).ok_or("ELF string outside table")?;
        let end = tail
            .iter()
            .position(|b| *b == 0)
            .ok_or("unterminated ELF string")?;
        Ok(&tail[..end])
    }
}

struct Section {
    name: usize,
    kind: u32,
    flags: u64,
    addr: usize,
    file: usize,
    size: usize,
    link: usize,
    info: usize,
    align: usize,
    entry_size: usize,
}
struct Segment {
    kind: u32,
    flags: u32,
    file: usize,
    addr: usize,
    file_size: usize,
    size: usize,
}
pub struct Extracted {
    pub file_range: Range<usize>,
    pub virtual_address: usize,
    pub entry_address: usize,
    pub bytes: Vec<u8>,
}

/// Runtime acceptance excludes relocatable packaging fixtures.
pub fn extract_executable(
    data: &[u8],
    manifest: &Manifest,
    literal: &[u8],
) -> Result<Extracted, String> {
    if !matches!(Read(data).u16(16)?, 2 | 3) {
        return Err("running ELF must be ET_EXEC or ET_DYN".into());
    }
    extract(data, manifest, literal)
}
fn contains(base: usize, size: usize, at: usize, len: usize) -> Result<bool, String> {
    Ok(base <= at && add(at, len)? <= add(base, size)?)
}
fn overlaps(a: usize, n: usize, b: usize, m: usize) -> Result<bool, String> {
    Ok(n != 0 && m != 0 && a < add(b, m)? && b < add(a, n)?)
}
fn page_range(at: usize, size: usize) -> Result<Range<usize>, String> {
    if size == 0 {
        return Ok(at..at);
    }
    let end = add(at, size)?;
    let end = add(
        end,
        (LINUX_PAGE_SIZE - end % LINUX_PAGE_SIZE) % LINUX_PAGE_SIZE,
    )?;
    Ok(at - at % LINUX_PAGE_SIZE..end)
}
fn overlapping_pages(a: usize, n: usize, b: usize, m: usize) -> Result<bool, String> {
    let a = page_range(a, n)?;
    let b = page_range(b, m)?;
    Ok(!a.is_empty() && !b.is_empty() && a.start < b.end && b.start < a.end)
}
fn compare(actual: &[u8], expected: &[u8]) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err("ELF image extent differs from literal".into());
    }
    if let Some(at) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        return Err(format!("ELF image byte {at:#x} differs from literal"));
    }
    Ok(())
}

/// Accepts our ET_REL packaging objects, static ET_EXEC and static PIE ET_DYN.
/// Executables require section/symbol tables and a unique RX, non-W PT_LOAD.
/// RELA destinations are checked independently in sections AND PT_DYNAMIC;
/// REL, RELR, packed/unknown dynamic encodings and external loaders fail closed.
pub fn extract(data: &[u8], manifest: &Manifest, literal: &[u8]) -> Result<Extracted, String> {
    manifest.validate()?;
    compare(&manifest.bytes(), literal)?;
    let r = Read(data);
    r.bytes(0, 64)?;
    if r.bytes(0, 7)? != b"\x7fELF\x02\x01\x01"
        || !matches!(r.bytes(7, 1)?[0], 0 | 3)
        || r.bytes(8, 8)?.iter().any(|b| *b != 0)
        || r.u16(18)? != 183
        || r.u32(20)? != 1
        || r.u32(48)? != 0
        || r.u16(52)? != 64
    {
        return Err("requires ELF64 little-endian AArch64, System V/Linux ABI version zero".into());
    }
    let kind = r.u16(16)?;
    if !matches!(kind, 1..=3) {
        return Err("requires ET_REL, ET_EXEC or ET_DYN".into());
    }
    let phoff = r.size(32)?;
    let shoff = r.size(40)?;
    let phnum = r.u16(56)? as usize;
    let shnum = r.u16(60)? as usize;
    let names = r.u16(62)? as usize;
    if shnum == 0
        || shnum >= 0xff00
        || names == 0
        || names >= shnum
        || r.u16(58)? != 64
        || shoff < 64
        || !shoff.is_multiple_of(8)
    {
        return Err("missing/extended/malformed ELF section table".into());
    }
    r.bytes(shoff, mul(shnum, 64)?)?;
    if r.bytes(shoff, 64)?.iter().any(|b| *b != 0) {
        return Err("nonzero ELF null section".into());
    }
    let mut sections = Vec::new();
    for i in 0..shnum {
        let o = shoff + i * 64;
        let s = Section {
            name: r.u32(o)? as usize,
            kind: r.u32(o + 4)?,
            flags: r.u64(o + 8)?,
            addr: r.size(o + 16)?,
            file: r.size(o + 24)?,
            size: r.size(o + 32)?,
            link: r.u32(o + 40)? as usize,
            info: r.u32(o + 44)? as usize,
            align: r.size(o + 48)?,
            entry_size: r.size(o + 56)?,
        };
        add(s.addr, s.size)?;
        if s.kind != 8 {
            r.bytes(s.file, s.size)?;
        } // SHT_NOBITS has no file bytes.
        if s.align > 1 && (!s.align.is_power_of_two() || !s.addr.is_multiple_of(s.align)) {
            return Err("invalid ELF section alignment".into());
        }
        if i != 0 && s.kind != 8 && s.size != 0 {
            if overlaps(s.file, s.size, 0, 64)? || overlaps(s.file, s.size, shoff, mul(shnum, 64)?)?
            {
                return Err("ELF section overlaps header/table".into());
            }
            for other in &sections {
                let other: &Section = other;
                if other.kind != 8 && overlaps(s.file, s.size, other.file, other.size)? {
                    return Err("overlapping ELF file sections".into());
                }
            }
        }
        sections.push(s);
    }
    let strings = &sections[names];
    if strings.kind != 3 {
        return Err("ELF section names are not a string table".into());
    }
    let strings = Read(r.bytes(strings.file, strings.size)?);
    let mut image_index = None;
    for (i, s) in sections.iter().enumerate() {
        if strings.string(s.name)? == b".laser_image" && image_index.replace(i).is_some() {
            return Err("duplicate ELF image section".into());
        }
    }
    let image_index = image_index.ok_or("missing ELF .laser_image section")?;
    let image = &sections[image_index];
    if image.kind != 1
        || image.flags != 6
        || image.size != literal.len()
        || image.align < 4
        || !image.file.is_multiple_of(4)
        || !image.addr.is_multiple_of(4)
    {
        return Err("invalid ELF image section type/flags/extent/alignment".into());
    }
    let bytes = r.bytes(image.file, image.size)?;
    compare(bytes, literal)?;
    check_symbols(&r, &sections, image_index, manifest)?;

    let mut segments: Vec<Segment> = Vec::new();
    if kind == 1 {
        if phnum != 0 || phoff != 0 || image.addr != 0 {
            return Err("ET_REL unexpectedly has segments or image address".into());
        }
    } else {
        if phnum == 0 || phnum == 0xffff || r.u16(54)? != 56 || phoff < 64 {
            return Err("missing/extended/malformed ELF program table".into());
        }
        r.bytes(phoff, mul(phnum, 56)?)?;
        if !phoff.is_multiple_of(8) || overlaps(phoff, mul(phnum, 56)?, shoff, mul(shnum, 64)?)? {
            return Err("misaligned/overlapping ELF header tables".into());
        }
        for i in 0..phnum {
            let o = phoff + i * 56;
            let s = Segment {
                kind: r.u32(o)?,
                flags: r.u32(o + 4)?,
                file: r.size(o + 8)?,
                addr: r.size(o + 16)?,
                file_size: r.size(o + 32)?,
                size: r.size(o + 40)?,
            };
            r.bytes(s.file, s.file_size)?;
            add(s.addr, s.size)?;
            let align = r.size(o + 48)?;
            if s.file_size > s.size
                || (align > 1 && (!align.is_power_of_two() || s.addr % align != s.file % align))
            {
                return Err("invalid ELF segment size/alignment".into());
            }
            match s.kind {
                // NULL, LOAD, DYNAMIC, NOTE, PHDR, TLS, GNU_EH_FRAME/STACK/RELRO/PROPERTY.
                0 | 1 | 2 | 4 | 6 | 7 | 0x6474e550..=0x6474e553 => {}
                _ => return Err("unsupported ELF program segment (including PT_INTERP)".into()),
            }
            if s.kind == 1 {
                // p_align can be smaller than a deployment page (or 0/1).
                // Linux also requires file/VA congruence at the page size.
                if s.addr % LINUX_PAGE_SIZE != s.file % LINUX_PAGE_SIZE {
                    return Err("invalid ELF PT_LOAD 64 KiB page alignment".into());
                }
                for other in segments.iter().filter(|s| s.kind == 1) {
                    if overlapping_pages(s.addr, s.size, other.addr, other.size)? {
                        return Err("overlapping ELF PT_LOAD page ranges".into());
                    }
                }
            }
            segments.push(s);
        }
        let mut image_load = None;
        for (i, s) in segments.iter().enumerate().filter(|(_, s)| s.kind == 1) {
            if overlaps(s.addr, s.size, image.addr, image.size)? {
                if !contains(s.addr, s.file_size, image.addr, image.size)?
                    || add(s.file, image.addr - s.addr)? != image.file
                    || s.flags != 5
                {
                    return Err(
                        "ELF image must be wholly file-backed by an RX non-writable PT_LOAD".into(),
                    );
                }
                if image_load.replace(i).is_some() {
                    return Err("ELF image needs exactly one RX PT_LOAD".into());
                }
            }
            if s.flags & 2 != 0 && overlaps(s.file, s.file_size, image.file, image.size)? {
                return Err("writable ELF file alias of image".into());
            }
        }
        let image_load = image_load.ok_or("ELF image needs exactly one RX PT_LOAD")?;
        // Byte equality survives a congruent remap of a partial final page.
        // Exclude all other segment kinds too, including page permission metadata.
        for (i, s) in segments.iter().enumerate() {
            if i != image_load && overlapping_pages(s.addr, s.size, image.addr, image.size)? {
                return Err("ELF segment overlaps image pages".into());
            }
        }
        for s in sections.iter().filter(|s| s.kind != 8 && s.size != 0) {
            if overlaps(s.file, s.size, phoff, mul(phnum, 56)?)? {
                return Err("ELF section overlaps program table".into());
            }
        }
    }
    check_relocations(&r, &sections, &segments, image_index, kind == 1)?;
    check_dynamic(&r, &sections, &segments)?;
    Ok(Extracted {
        file_range: image.file..add(image.file, image.size)?,
        virtual_address: image.addr,
        entry_address: add(image.addr, manifest.entry_offset)?,
        bytes: bytes.to_vec(),
    })
}

fn check_symbols(
    r: &Read<'_>,
    sections: &[Section],
    image: usize,
    m: &Manifest,
) -> Result<(), String> {
    let mut start = None;
    let mut end = None;
    let end_name = format!("{}_end", m.symbol);
    let mut tables = 0;
    for table in sections.iter().filter(|s| s.kind == 2) {
        tables += 1;
        if table.entry_size != 24
            || !table.size.is_multiple_of(24)
            || table.link >= sections.len()
            || sections[table.link].kind != 3
            || table.info > table.size / 24
        {
            return Err("invalid ELF symbol table".into());
        }
        let names = &sections[table.link];
        let names = Read(r.bytes(names.file, names.size)?);
        for i in 0..table.size / 24 {
            let o = table.file + i * 24;
            let name = names.string(r.u32(o)? as usize)?;
            if name == m.symbol.as_bytes() || name == end_name.as_bytes() {
                let is_start = name == m.symbol.as_bytes();
                if r.bytes(o + 4, 1)?[0] != (if is_start { 0x11 } else { 0x10 })
                    || r.bytes(o + 5, 1)?[0] != 0
                    || r.u16(o + 6)? as usize != image
                    || r.size(o + 16)? != (if is_start { sections[image].size } else { 0 })
                {
                    return Err("invalid ELF global image symbol".into());
                }
                let slot = if is_start { &mut start } else { &mut end };
                if slot.replace(r.size(o + 8)?).is_some() {
                    return Err("duplicate ELF extent symbol".into());
                }
            }
        }
    }
    if tables != 1
        || start != Some(sections[image].addr)
        || end != Some(add(sections[image].addr, sections[image].size)?)
    {
        return Err("missing/incorrect ELF start/end symbol or stripped symbol table".into());
    }
    Ok(())
}

// Every accepted linked relocation must write wholly within a writable, non-X
// LOAD. This is deliberately stronger than excluding only the image's bytes;
// it also rejects writes that start just before the image and straddle it.
fn relocation_destination(segments: &[Segment], at: usize, kind: u32) -> Result<(), String> {
    let width = match kind {
        0 => 1, // Even NONE's named destination must stay outside executable bytes.
        257 | 1025..=1030 | 1032 => 8,
        258 => 4,
        259 => 2,
        1031 => 16, // TLSDESC is a pair of 64-bit words.
        _ => return Err(format!("unsupported ELF relocation type {kind}")),
    };
    for s in segments.iter().filter(|s| s.kind == 1 && s.flags & 3 == 2) {
        if contains(s.addr, s.size, at, width)? {
            return Ok(());
        }
    }
    Err(format!(
        "ELF relocation destination {at:#x} is not wholly in writable non-executable PT_LOAD"
    ))
}

fn rela(r: &Read<'_>, file: usize, size: usize, segments: &[Segment]) -> Result<(), String> {
    r.bytes(file, size)?;
    if !size.is_multiple_of(24) {
        return Err("invalid ELF RELA table size".into());
    }
    for i in 0..size / 24 {
        let o = file + i * 24;
        relocation_destination(segments, r.size(o)?, r.u64(o + 8)? as u32)?;
    }
    Ok(())
}

fn check_relocations(
    r: &Read<'_>,
    sections: &[Section],
    segments: &[Segment],
    image: usize,
    object: bool,
) -> Result<(), String> {
    for s in sections {
        if matches!(
            s.kind,
            9 | 19 | 0x60000001 | 0x60000002 | 0x6fffff00 | 0x70000004
        ) && s.size != 0
        {
            return Err("ELF REL/RELR/packed relocations unsupported".into());
        }
        if s.kind != 4 {
            continue;
        }
        if s.entry_size != 24
            || !s.size.is_multiple_of(24)
            || s.info >= sections.len()
            || s.link >= sections.len()
            || !matches!(sections[s.link].kind, 2 | 11)
        {
            return Err("invalid ELF RELA section".into());
        }
        if s.info == image && s.size != 0 {
            return Err("ELF section relocations target image".into());
        }
        if object {
            if s.info == 0 {
                return Err("ET_REL relocation needs a target section".into());
            }
            // Other object sections cannot alias the image (checked above).
            for i in 0..s.size / 24 {
                if r.size(s.file + i * 24)? >= sections[s.info].size {
                    return Err("ELF object relocation outside target".into());
                }
            }
        } else {
            rela(r, s.file, s.size, segments)?;
        }
    }
    Ok(())
}

fn mapped_file(segments: &[Segment], at: usize, size: usize) -> Result<usize, String> {
    for s in segments.iter().filter(|s| s.kind == 1) {
        if contains(s.addr, s.file_size, at, size)? {
            return add(s.file, at - s.addr);
        }
    }
    Err("ELF dynamic table outside file-backed PT_LOAD".into())
}

fn check_dynamic(r: &Read<'_>, sections: &[Section], segments: &[Segment]) -> Result<(), String> {
    let dynamic: Vec<_> = segments.iter().filter(|s| s.kind == 2).collect();
    let tables: Vec<_> = sections.iter().filter(|s| s.kind == 6).collect();
    if dynamic.is_empty() && tables.is_empty() {
        return Ok(());
    }
    if dynamic.len() != 1 || tables.len() != 1 {
        return Err("ELF dynamic segment/section mismatch".into());
    }
    let d = dynamic[0];
    let s = tables[0];
    if s.file != d.file
        || s.addr != d.addr
        || s.size != d.file_size
        || s.entry_size != 16
        || !s.size.is_multiple_of(16)
        || mapped_file(segments, d.addr, d.file_size)? != d.file
    {
        return Err("invalid ELF PT_DYNAMIC mapping".into());
    }
    let mut tags = BTreeMap::new();
    let mut terminated = false;
    for i in 0..d.file_size / 16 {
        let o = d.file + i * 16;
        let tag = r.u64(o)?;
        let value = r.u64(o + 8)?;
        if terminated {
            if tag != 0 || value != 0 {
                return Err("nonzero ELF dynamic padding".into());
            }
            continue;
        }
        if tag == 0 {
            terminated = true;
            continue;
        }
        // Closed list: unknown OS/processor tags could encode new fixup formats.
        match tag {
            2..=9
            | 10..=16
            | 20..=21
            | 23..=30
            | 32..=34
            | 0x6ffffef5
            | 0x6ffffff0
            | 0x6ffffff9
            | 0x6ffffffb..=0x6fffffff => {}
            _ => {
                return Err(format!(
                    "unsupported ELF dynamic tag {tag:#x} (REL/RELR/NEEDED included)"
                ))
            }
        }
        if tag == 30 && value & 4 != 0 {
            return Err("ELF dynamic text relocations forbidden".into());
        }
        if tags.insert(tag, value).is_some() {
            return Err("duplicate ELF dynamic tag".into());
        }
    }
    if !terminated {
        return Err("unterminated ELF dynamic table".into());
    }
    let get = |tag| -> Result<usize, String> {
        host(
            *tags
                .get(&tag)
                .ok_or("incomplete ELF dynamic relocation tuple")?,
        )
    };
    if [7, 8, 9].iter().any(|t| tags.contains_key(t)) {
        if get(9)? != 24 {
            return Err("invalid ELF DT_RELAENT".into());
        }
        let size = get(8)?;
        let file = mapped_file(segments, get(7)?, size)?;
        rela(r, file, size, segments)?;
        // DT_RELACOUNT lets startup skip each prefix entry's type check.
        // Bound that optimization and require the actual RELATIVE encodings.
        if let Some(count) = tags.get(&0x6ffffff9) {
            let count = host(*count)?;
            if count > size / 24 {
                return Err("ELF DT_RELACOUNT exceeds RELA table".into());
            }
            for i in 0..count {
                if r.u64(file + i * 24 + 8)? != 1027 {
                    return Err("ELF DT_RELACOUNT prefix is not symbol-free RELATIVE".into());
                }
            }
        }
    } else if tags.contains_key(&0x6ffffff9) {
        return Err("ELF DT_RELACOUNT without RELA table".into());
    }
    if [2, 20, 23].iter().any(|t| tags.contains_key(t)) {
        if get(20)? != 7 {
            return Err("ELF PLT relocations must use RELA".into());
        }
        let size = get(2)?;
        rela(r, mapped_file(segments, get(23)?, size)?, size, segments)?;
    }
    Ok(())
}
