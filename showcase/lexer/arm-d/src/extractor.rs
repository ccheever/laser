//! Bounds-checked reader, deliberately independent of writer.rs and its layouts.
// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — link/file/memory equality is deployment evidence
use crate::manifest::Manifest;
use std::ops::Range;

struct Read<'a>(&'a [u8]);
fn add(a: usize, b: usize) -> Result<usize, String> {
    a.checked_add(b).ok_or_else(|| "offset overflow".into())
}
fn mul(a: usize, b: usize) -> Result<usize, String> {
    a.checked_mul(b).ok_or_else(|| "size overflow".into())
}
fn host(x: u64) -> Result<usize, String> {
    usize::try_from(x).map_err(|_| "offset exceeds host size".into())
}
impl<'a> Read<'a> {
    fn bytes(&self, offset: usize, size: usize) -> Result<&'a [u8], String> {
        self.0
            .get(offset..add(offset, size)?)
            .ok_or_else(|| format!("truncated Mach-O at {offset}+{size}"))
    }
    fn u16(&self, o: usize) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.bytes(o, 2)?.try_into().unwrap()))
    }
    fn u32(&self, o: usize) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.bytes(o, 4)?.try_into().unwrap()))
    }
    fn u64(&self, o: usize) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.bytes(o, 8)?.try_into().unwrap()))
    }
    fn name(&self, o: usize) -> Result<&'a [u8], String> {
        let b = self.bytes(o, 16)?;
        Ok(&b[..b.iter().position(|b| *b == 0).unwrap_or(16)])
    }
}
#[derive(Clone)]
struct Segment {
    addr: usize,
    size: usize,
    file: usize,
    file_size: usize,
    maxprot: u32,
    prot: u32,
}
struct Section {
    addr: usize,
    size: usize,
    file: usize,
    segment: usize,
    ordinal: usize,
    flags: u32,
    relocations: u32,
}
struct Command {
    kind: u32,
    offset: usize,
    size: usize,
}

pub struct Extracted {
    pub file_range: Range<usize>,
    pub virtual_address: usize,
    pub entry_address: usize,
    pub bytes: Vec<u8>,
}

pub fn compare(actual: &[u8], expected: &[u8]) -> Result<(), String> {
    if actual.len() != expected.len() {
        return Err(format!(
            "extent size {} != literal {}",
            actual.len(),
            expected.len()
        ));
    }
    if let Some(at) = actual.iter().zip(expected).position(|(a, b)| a != b) {
        return Err(format!(
            "image byte {at:#x}: {:#04x} != literal {:#04x}",
            actual[at], expected[at]
        ));
    }
    Ok(())
}

/// Checks the entire extent and returns the exact section-backed file slice.
/// Modern chains and ordinary dyld rebase/bind bytecode are supported.
/// Threaded binds and dynamic relocation tables fail closed (see README).
pub fn extract(data: &[u8], manifest: &Manifest, literal: &[u8]) -> Result<Extracted, String> {
    manifest.validate()?;
    compare(&manifest.bytes(), literal)?;
    let r = Read(data);
    r.bytes(0, 32)?;
    if r.u32(0)? != 0xfeedfacf || r.u32(4)? != 0x0100000c || r.u32(8)? != 0 {
        return Err("requires thin little-endian ARM64_ALL Mach-O".into());
    }
    let filetype = r.u32(12)?;
    if !matches!(filetype, 1 | 2) {
        return Err("requires MH_OBJECT or MH_EXECUTE".into());
    }
    let count = r.u32(16)? as usize;
    let command_end = add(32, r.u32(20)? as usize)?;
    r.bytes(32, command_end - 32)?;
    if count > (command_end - 32) / 8 {
        return Err("invalid command count".into());
    }
    let mut commands = Vec::new();
    let mut offset = 32;
    for _ in 0..count {
        if add(offset, 8)? > command_end {
            return Err("load command outside table".into());
        }
        let kind = r.u32(offset)?;
        let size = r.u32(offset + 4)? as usize;
        if size < 8 || !size.is_multiple_of(8) || add(offset, size)? > command_end {
            return Err("invalid load command size".into());
        }
        commands.push(Command { kind, offset, size });
        offset += size;
    }
    if offset != command_end {
        return Err("load command table size mismatch".into());
    }
    let mut segments = Vec::new();
    let mut sections = Vec::new();
    let mut ordinal = 0;
    let mut symtab = None;
    for c in &commands {
        let o = c.offset;
        match c.kind {
            0x19 => {
                if c.size < 72 {
                    return Err("short segment command".into());
                }
                let n = r.u32(o + 64)? as usize;
                if add(72, mul(n, 80)?)? != c.size {
                    return Err("segment/section command size mismatch".into());
                }
                // [observed] SDK loader.h: HIGHVM shifts the file mapping;
                // PROTECTED_VERSION_1 decrypts bytes. Only NORELOC and READ_ONLY
                // preserve the ordinary file-to-VM mapping used below/chains.
                // Unknown flags fail closed on every segment, not just __TEXT.
                if r.u32(o + 68)? & !0x14 != 0 {
                    return Err("unsupported segment mapping flags".into());
                }
                let seg = Segment {
                    addr: host(r.u64(o + 24)?)?,
                    size: host(r.u64(o + 32)?)?,
                    file: host(r.u64(o + 40)?)?,
                    file_size: host(r.u64(o + 48)?)?,
                    maxprot: r.u32(o + 56)?,
                    prot: r.u32(o + 60)?,
                };
                add(seg.addr, seg.size)?;
                r.bytes(seg.file, seg.file_size)?;
                if seg.file_size > seg.size {
                    return Err("segment file size exceeds VM size".into());
                }
                if segments.iter().any(|s: &Segment| {
                    seg.size != 0
                        && s.size != 0
                        && seg.addr < s.addr + s.size
                        && s.addr < seg.addr + seg.size
                }) {
                    return Err("overlapping VM segments".into());
                }
                for i in 0..n {
                    let s = o + 72 + i * 80;
                    ordinal += 1;
                    let relocs = r.u32(s + 60)?;
                    r.bytes(r.u32(s + 56)? as usize, mul(relocs as usize, 8)?)?;
                    if relocs != 0 {
                        return Err("section relocations unsupported in deployment image".into());
                    }
                    if r.name(s)? == b"__chain_starts" {
                        return Err("firmware chain-start sections unsupported".into());
                    }
                    if r.name(s)? == b"__text" && r.name(s + 16)? == b"__TEXT" {
                        if filetype == 2 && r.name(o + 8)? != b"__TEXT" {
                            return Err("image section is not in the __TEXT segment".into());
                        }
                        sections.push(Section {
                            addr: host(r.u64(s + 32)?)?,
                            size: host(r.u64(s + 40)?)?,
                            file: r.u32(s + 48)? as usize,
                            segment: segments.len(),
                            ordinal,
                            flags: r.u32(s + 64)?,
                            relocations: relocs,
                        });
                    }
                }
                segments.push(seg);
            }
            2 => {
                if c.size != 24 || symtab.replace(o).is_some() {
                    return Err("invalid/duplicate LC_SYMTAB".into());
                }
            }
            0x22 | 0x80000022 => {
                if c.size != 48 {
                    return Err("short LC_DYLD_INFO".into());
                }
                for f in [8, 16, 24, 32] {
                    let length = r.u32(o + f + 4)? as usize;
                    r.bytes(r.u32(o + f)? as usize, length)?;
                }
            }
            0xb => {
                if c.size != 80 {
                    return Err("short LC_DYSYMTAB".into());
                }
                for f in [64, 72] {
                    let n = r.u32(o + f + 4)? as usize;
                    r.bytes(r.u32(o + f)? as usize, mul(n, 8)?)?;
                    if n != 0 {
                        return Err("dynamic relocation tables unsupported".into());
                    }
                }
            }
            0x21 | 0x2c => {
                if c.size < 20 || r.u32(o + 16)? != 0 {
                    return Err("encrypted image unsupported".into());
                }
            }
            0x38 => return Err("function-variant fixups unsupported".into()),
            _ => {}
        }
    }
    let st = symtab.ok_or("missing LC_SYMTAB (do not strip image symbols)")?;
    let symbols = r.u32(st + 8)? as usize;
    let nsyms = r.u32(st + 12)? as usize;
    r.bytes(symbols, mul(nsyms, 16)?)?;
    let strings = r.bytes(r.u32(st + 16)? as usize, r.u32(st + 20)? as usize)?;
    let start_name = format!("_{}", manifest.symbol);
    let end_name = format!("_{}_end", manifest.symbol);
    let mut start = None;
    let mut end = None;
    for i in 0..nsyms {
        let o = symbols + i * 16;
        let index = r.u32(o)? as usize;
        let suffix = strings.get(index..).ok_or("symbol string outside table")?;
        let len = suffix
            .iter()
            .position(|b| *b == 0)
            .ok_or("unterminated symbol string")?;
        let name = &suffix[..len];
        let slot = if name == start_name.as_bytes() {
            &mut start
        } else if name == end_name.as_bytes() {
            &mut end
        } else {
            continue;
        };
        if r.bytes(o + 4, 1)?[0] != 0x0f {
            return Err("image symbol must be external N_SECT".into());
        }
        let entry = (host(r.u64(o + 8)?)?, r.bytes(o + 5, 1)?[0] as usize);
        if slot.replace(entry).is_some() {
            return Err("duplicate image symbol".into());
        }
    }
    let (base, section) = start.ok_or("missing image start symbol")?;
    let (limit, end_section) = end.ok_or("missing image end symbol")?;
    if section == 0
        || section != end_section
        || limit.checked_sub(base) != Some(literal.len())
        || base % 4 != 0
    {
        return Err("image symbol extent/size/alignment mismatch".into());
    }
    let s = sections
        .iter()
        .find(|s| s.ordinal == section)
        .ok_or("image symbols outside __TEXT,__text")?;
    let seg = &segments[s.segment];
    if s.flags & 0xff != 0 || s.relocations != 0 {
        return Err("image section is nonregular or has relocations".into());
    }
    if seg.prot & 5 != 5 || seg.prot & 2 != 0 {
        return Err("image segment must be readable, executable, nonwritable".into());
    }
    if filetype == 2 && (seg.maxprot & 5 != 5 || seg.maxprot & 2 != 0) {
        return Err("image segment maximum protection must be RX without write".into());
    }
    if base < s.addr
        || limit > add(s.addr, s.size)?
        || s.addr < seg.addr
        || add(s.addr, s.size)? > add(seg.addr, seg.size)?
    {
        return Err("image outside section/segment".into());
    }
    if s.file < command_end
        || s.file < seg.file
        || add(s.file, s.size)? > add(seg.file, seg.file_size)?
        || s.file - seg.file != s.addr - seg.addr
    {
        return Err("inconsistent section file/VM mapping".into());
    }
    r.bytes(s.file, s.size)?;
    for c in &commands {
        if matches!(c.kind, 0x22 | 0x80000022) {
            for f in [8, 16, 24, 32] {
                let bytes = r.bytes(
                    r.u32(c.offset + f)? as usize,
                    r.u32(c.offset + f + 4)? as usize,
                )?;
                check_legacy(bytes, &segments, s.segment, f == 8, f == 32)
                    .map_err(|e| format!("dyld info field {f}: {e}"))?;
            }
        }
        if c.kind == 0x80000034 {
            if c.size != 16 {
                return Err("invalid LC_DYLD_CHAINED_FIXUPS".into());
            }
            let bytes = r.bytes(
                r.u32(c.offset + 8)? as usize,
                r.u32(c.offset + 12)? as usize,
            )?;
            if !bytes.is_empty() {
                check_chains(bytes, data, &segments, s.segment)?;
            }
        }
    }
    let file_start = add(s.file, base - s.addr)?;
    let actual = r.bytes(file_start, literal.len())?;
    compare(actual, literal)?;
    let entry_address = add(base, manifest.entry_offset)?;
    if entry_address >= limit {
        return Err("entry outside image extent".into());
    }
    Ok(Extracted {
        file_range: file_start..add(file_start, literal.len())?,
        virtual_address: base,
        entry_address,
        bytes: actual.to_vec(),
    })
}

// [observed] REBASE/BIND opcode constants are in SDK mach-o/loader.h.
// Destinations are checked in batches, avoiding loops controlled by file counts.
fn check_legacy(
    bytes: &[u8],
    segments: &[Segment],
    image_segment: usize,
    rebase: bool,
    lazy: bool,
) -> Result<(), String> {
    let mut p = 0;
    let mut segment = None;
    let mut offset = 0;
    let mut kind = if rebase { 0 } else { 1 };
    while p < bytes.len() {
        let b = bytes[p];
        p += 1;
        let op = b & 0xf0;
        let imm = (b & 15) as usize;
        if op == 0 {
            if lazy {
                segment = None;
                offset = 0;
                kind = 1;
                if p == bytes.len() {
                    return Ok(());
                }
                continue;
            }
            if bytes[p..].iter().any(|b| *b != 0) {
                return Err("nonzero bytes after dyld DONE".into());
            }
            return Ok(());
        }
        let mut count = 0;
        let mut skip = 0;
        if rebase {
            match op {
                0x10 => kind = imm,
                0x20 => {
                    segment = Some(imm);
                    offset = uleb(bytes, &mut p)?;
                }
                0x30 => offset = add(offset, uleb(bytes, &mut p)?)?,
                0x40 => offset = add(offset, mul(imm, 8)?)?,
                0x50 => count = imm,
                0x60 => count = uleb(bytes, &mut p)?,
                0x70 => {
                    count = 1;
                    skip = uleb(bytes, &mut p)?;
                }
                0x80 => {
                    count = uleb(bytes, &mut p)?;
                    skip = uleb(bytes, &mut p)?;
                }
                _ => return Err("unknown dyld rebase opcode".into()),
            }
        } else {
            match op {
                0x10 | 0x30 => {}
                0x20 => {
                    uleb(bytes, &mut p)?;
                }
                0x40 => {
                    let rest = bytes.get(p..).ok_or("truncated dyld symbol")?;
                    p = add(
                        p,
                        add(
                            rest.iter()
                                .position(|b| *b == 0)
                                .ok_or("unterminated dyld symbol")?,
                            1,
                        )?,
                    )?;
                }
                0x50 => kind = imm,
                0x60 => {
                    // Addend does not affect the destination; consume bounded SLEB.
                    let mut ended = false;
                    for _ in 0..10 {
                        let b = *bytes.get(p).ok_or("truncated SLEB")?;
                        p += 1;
                        if b & 128 == 0 {
                            ended = true;
                            break;
                        }
                    }
                    if !ended {
                        return Err("SLEB overflow".into());
                    }
                }
                0x70 => {
                    segment = Some(imm);
                    offset = uleb(bytes, &mut p)?;
                }
                0x80 => offset = add(offset, uleb(bytes, &mut p)?)?,
                0x90 => count = 1,
                0xa0 => {
                    count = 1;
                    skip = uleb(bytes, &mut p)?;
                }
                0xb0 => {
                    count = 1;
                    skip = mul(imm, 8)?;
                }
                0xc0 => {
                    count = uleb(bytes, &mut p)?;
                    skip = uleb(bytes, &mut p)?;
                }
                _ => return Err("unknown/threaded dyld bind opcode".into()),
            }
        }
        if let Some(i) = segment {
            if i >= segments.len() || offset > segments[i].size {
                return Err("dyld destination outside segment".into());
            }
        }
        if count != 0 {
            let i = segment.ok_or("dyld fixup before destination segment")?;
            let width = match kind {
                1 => 8,
                2 | 3 => 4,
                _ => return Err("unknown dyld fixup type".into()),
            };
            let stride = add(8, skip)?;
            let last = add(offset, mul(count - 1, stride)?)?;
            if add(last, width)? > segments[i].size {
                return Err("dyld fixup outside segment".into());
            }
            if i == image_segment {
                return Err("dyld rebase/bind fixup in image segment".into());
            }
            offset = add(offset, mul(count, stride)?)?;
        }
    }
    // [observed] Apple's linker can end a rebase stream at its advertised byte
    // length without emitting DONE; all complete opcodes above were checked.
    Ok(())
}
fn uleb(bytes: &[u8], p: &mut usize) -> Result<usize, String> {
    let mut out = 0u64;
    for shift in (0..=63).step_by(7) {
        let b = *bytes.get(*p).ok_or("truncated ULEB")?;
        *p += 1;
        if shift == 63 && b & 0x7f > 1 {
            return Err("ULEB overflow".into());
        }
        out |= u64::from(b & 127) << shift;
        if b & 128 == 0 {
            return host(out);
        }
    }
    Err("ULEB overflow".into())
}

// We conservatively reject every chain in the image's entire segment. A chain
// elsewhere in __TEXT cannot silently become an in-image write. __DATA chains
// remain allowed; metadata cannot redirect them into the protected segment.
fn check_chains(
    bytes: &[u8],
    file: &[u8],
    segments: &[Segment],
    image_segment: usize,
) -> Result<(), String> {
    let r = Read(bytes);
    r.bytes(0, 28)?;
    if r.u32(0)? != 0 {
        return Err("unknown chained-fixups version".into());
    }
    check_chain_imports(&r)?;
    let starts = r.u32(4)? as usize;
    let count = r.u32(starts)? as usize;
    if count != segments.len() {
        return Err("chain segment count mismatch".into());
    }
    r.bytes(add(starts, 4)?, mul(count, 4)?)?;
    let base = segments
        .iter()
        .find(|s| s.file == 0 && s.file_size > 0)
        .ok_or("missing mapped Mach header")?
        .addr;
    for (i, seg) in segments.iter().enumerate() {
        let offset = r.u32(add(starts + 4, mul(i, 4)?)?)? as usize;
        if offset == 0 {
            continue;
        }
        let pos = add(starts, offset)?;
        let size = r.u32(pos)? as usize;
        if size < 22 {
            return Err("short chain segment".into());
        }
        let info = Read(r.bytes(pos, size)?);
        let page_size = info.u16(4)? as usize;
        let pages = info.u16(20)? as usize;
        if !matches!(page_size, 4096 | 16384)
            || host(info.u64(8)?)?
                != seg
                    .addr
                    .checked_sub(base)
                    .ok_or("chain segment below image base")?
        {
            return Err("invalid chain page size/segment offset".into());
        }
        info.bytes(22, mul(pages, 2)?)?;
        if pages != 0 && mul(pages - 1, page_size)? >= seg.size {
            return Err("chain pages outside segment".into());
        }
        if i == image_segment {
            for page in 0..pages {
                if info.u16(22 + page * 2)? != 0xffff {
                    return Err("fixup chain in image segment".into());
                }
            }
        } else {
            let format = info.u16(6)?;
            for page in 0..pages {
                let start = info.u16(22 + page * 2)?;
                if start == 0xffff {
                    continue;
                }
                let mut starts = Vec::new();
                if start & 0x8000 == 0 {
                    starts.push(start as usize);
                } else {
                    let mut index = (start & 0x7fff) as usize;
                    if index < pages {
                        return Err("chain overflow index overlaps page table".into());
                    }
                    loop {
                        let v = info.u16(add(22, mul(index, 2)?)?)?;
                        starts.push((v & 0x7fff) as usize);
                        if v & 0x8000 != 0 {
                            break;
                        }
                        index = add(index, 1)?;
                    }
                }
                let (stride, mask) = match format {
                    2 | 6 => (4, 0xfffu64),
                    1 | 9 | 12 => (8, 0x7ff),
                    7 | 10 => (4, 0x7ff),
                    _ => return Err("unsupported chained pointer format".into()),
                };
                let mut visited = vec![false; page_size / 4];
                for mut at in starts {
                    loop {
                        if at % 4 != 0 || add(at, 8)? > page_size {
                            return Err("chain pointer outside/alignment of page".into());
                        }
                        if std::mem::replace(&mut visited[at / 4], true) {
                            return Err("repeated chain pointer".into());
                        }
                        let in_segment = add(mul(page, page_size)?, at)?;
                        if add(in_segment, 8)? > seg.file_size {
                            return Err("chain pointer outside file-backed segment".into());
                        }
                        let pointer = Read(file).u64(add(seg.file, in_segment)?)?;
                        let next = host((pointer >> 51) & mask)?;
                        if next == 0 {
                            break;
                        }
                        at = add(at, mul(next, stride)?)?;
                    }
                }
            }
        }
    }
    Ok(())
}

// [observed] SDK fixup-chains.h: import records are 4, 8 or 16 bytes;
// name_offset is relative to the uncompressed symbol pool, not the Mach-O.
fn check_chain_imports(r: &Read<'_>) -> Result<(), String> {
    let imports = r.u32(8)? as usize;
    let symbols = r.u32(12)? as usize;
    let count = r.u32(16)? as usize;
    let format = r.u32(20)?;
    let width = match format {
        1 => 4,
        2 => 8,
        3 => 16,
        _ => return Err("unsupported chained import format".into()),
    };
    if r.u32(24)? != 0 {
        return Err("compressed/unknown chained symbol format unsupported".into());
    }
    let table_size = mul(count, width)?;
    r.bytes(imports, table_size)?;
    r.bytes(symbols, 0)?;
    if count != 0 && (imports < 28 || symbols < add(imports, table_size)?) {
        return Err("chained import/symbol tables overlap header or each other".into());
    }
    let pool = &r.0[symbols..];
    for i in 0..count {
        let at = add(imports, mul(i, width)?)?;
        let name = if format == 3 {
            host(r.u64(at)? >> 32)?
        } else {
            (r.u32(at)? >> 9) as usize
        };
        let suffix = pool.get(name..).ok_or("chained symbol name outside pool")?;
        if !suffix.contains(&0) {
            return Err("unterminated chained symbol name".into());
        }
    }
    Ok(())
}

/// Checks a complete Rust image object and its exclusive linker end symbol.
// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — full loaded-object equality precedes calling
pub fn check_loaded_image(
    image: &[u8],
    end: *const u8,
    entry_offset: usize,
    literal: &[u8],
) -> Result<usize, String> {
    let base = image.as_ptr();
    if (base as usize).checked_add(image.len()) != Some(end as usize) {
        return Err("loaded end symbol differs from image object end".into());
    }
    let entry = loaded_entry(base, image.len(), entry_offset, literal.len())?;
    compare(image, literal)?;
    Ok(entry)
}

fn loaded_entry(
    base: *const u8,
    extent: usize,
    entry_offset: usize,
    literal_size: usize,
) -> Result<usize, String> {
    if extent != literal_size
        || extent > isize::MAX as usize
        || base.is_null()
        || !(base as usize).is_multiple_of(4)
        || !entry_offset.is_multiple_of(4)
        || entry_offset >= extent
    {
        return Err("invalid loaded extent/entry".into());
    }
    let entry = (base as usize)
        .checked_add(entry_offset)
        .ok_or("loaded entry overflow")?;
    (base as usize)
        .checked_add(extent)
        .ok_or("loaded extent overflow")?;
    Ok(entry)
}

/// # Safety
/// `base` must have provenance for one live allocation containing `extent`
/// initialized readable bytes, including all pool and padding bytes, for this
/// call. Used for separately allocated test mappings; linked images use the
/// complete array object through `check_loaded_image` instead.
pub unsafe fn check_loaded(
    base: *const u8,
    extent: usize,
    entry_offset: usize,
    literal: &[u8],
) -> Result<usize, String> {
    let entry = loaded_entry(base, extent, entry_offset, literal.len())?;
    compare(std::slice::from_raw_parts(base, extent), literal)?;
    Ok(entry)
}
