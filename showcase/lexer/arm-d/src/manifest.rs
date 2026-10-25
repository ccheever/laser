//! Export schema and independently supplied literal-words certificate.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — whole extent and entry contract
use crate::{
    digest::sha256,
    json::{self, Json},
};

pub const ENTRY_REGISTERS: &str =
    "x0=src x1=n x2=tokens x3=tokenCapacity x4=refusals x5=scratch x6=frames";
pub const RESULT_REGISTERS: &str = "x0=ntok x1=nref x2=consumed";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pool {
    pub name: String,
    pub offset: usize,
    pub bytes: usize,
}
#[derive(Clone, Debug)]
pub struct Manifest {
    pub symbol: String,
    pub words: Vec<u32>,
    pub code_words: usize,
    pub code_bitmap: Vec<bool>,
    pub entry_offset: usize,
    pub pools: Vec<Pool>,
    pub frame_bytes: usize,
    pub frame_align: usize,
    pub words_sha256: String,
    pub frozen_program_hash: String,
    pub relation_hash: String,
    pub machine_hash: String,
}
pub fn word(s: &str) -> Result<u32, String> {
    let hex = s.strip_prefix("0x").ok_or("word must start with 0x")?;
    if hex.len() != 8 {
        return Err("word must have eight hex digits".into());
    }
    u32::from_str_radix(hex, 16).map_err(|e| e.to_string())
}
impl Manifest {
    pub fn parse(text: &str) -> Result<Self, String> {
        let j = json::parse(text)?;
        let s = |key| -> Result<String, String> { Ok(j.field(key)?.string()?.to_owned()) };
        let n = |key| j.field(key)?.number();
        if s("format")? != "laser-arm64-image-v1" {
            return Err("unknown manifest format".into());
        }
        if s("entryRegisters")? != ENTRY_REGISTERS || s("resultRegisters")? != RESULT_REGISTERS {
            return Err("unsupported register contract".into());
        }
        let words = j
            .field("words")?
            .array()?
            .iter()
            .map(|v| word(v.string()?))
            .collect::<Result<Vec<_>, _>>()?;
        let code_words = n("codeWords")?;
        let code_bitmap = match j.optional("codeBitmap")? {
            None => (0..words.len()).map(|i| i < code_words).collect(),
            Some(v) => v
                .array()?
                .iter()
                .map(|x| match x {
                    Json::Bool(b) => Ok(*b),
                    _ => Err("codeBitmap must contain one boolean per image word".into()),
                })
                .collect::<Result<Vec<_>, String>>()?,
        };
        let pools = j
            .field("pools")?
            .array()?
            .iter()
            .map(|p| {
                Ok(Pool {
                    name: p.field("name")?.string()?.to_owned(),
                    offset: p.field("offset")?.number()?,
                    bytes: p.field("bytes")?.number()?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let image = Self {
            symbol: s("symbol")?,
            words,
            code_words,
            code_bitmap,
            entry_offset: n("entryOffset")?,
            pools,
            frame_bytes: n("frameBytes")?,
            frame_align: n("frameAlign")?,
            words_sha256: s("wordsSha256")?,
            frozen_program_hash: s("frozenProgramHash")?,
            relation_hash: s("relationHash")?,
            machine_hash: s("machineHash")?,
        };
        image.validate()?;
        Ok(image)
    }
    pub fn bytes(&self) -> Vec<u8> {
        self.words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
    pub fn validate(&self) -> Result<(), String> {
        let size = self
            .words
            .len()
            .checked_mul(4)
            .ok_or("image size overflow")?;
        if size == 0 || size > u32::MAX as usize {
            return Err("invalid image size".into());
        }
        if self.symbol.is_empty()
            || self.symbol.len() > 200
            || !self
                .symbol
                .bytes()
                .enumerate()
                .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit()))
        {
            return Err("invalid C symbol".into());
        }
        if self.code_words > self.words.len()
            || self.code_bitmap.len() != self.words.len()
            || self.code_bitmap.iter().filter(|b| **b).count() != self.code_words
            || !self.entry_offset.is_multiple_of(4)
            || self.entry_offset >= size
            || !self.code_bitmap[self.entry_offset / 4]
        {
            return Err("invalid code extent/bitmap/entry offset".into());
        }
        if self.frame_bytes != 25904 || self.frame_align != 16 {
            return Err("S3 requires frameBytes=25904, frameAlign=16".into());
        }
        for (i, p) in self.pools.iter().enumerate() {
            let end = p.offset.checked_add(p.bytes).ok_or("pool overflow")?;
            if p.name.is_empty()
                || p.name.split_whitespace().count() != 1
                || p.bytes == 0
                || end > size
            {
                return Err("invalid pool extent/name".into());
            }
            if (p.offset / 4..end.div_ceil(4)).any(|w| self.code_bitmap[w]) {
                return Err("pool overlaps fetchable code".into());
            }
            if self.pools[..i]
                .iter()
                .any(|q| q.name == p.name || (p.offset < q.offset + q.bytes && q.offset < end))
            {
                return Err("duplicate/overlapping pool".into());
            }
        }
        if sha256(&self.bytes()) != self.words_sha256 {
            return Err("wordsSha256 mismatch (hash is LE image bytes)".into());
        }
        if [
            &self.frozen_program_hash,
            &self.relation_hash,
            &self.machine_hash,
        ]
        .iter()
        .any(|s| s.is_empty())
        {
            return Err("missing provenance hash".into());
        }
        Ok(())
    }
    /// This input must come from B's independent, kernel-checked literal exporter.
    /// It is never synthesized from the JSON by the writer or build script.
    pub fn check_literal(&self, text: &str) -> Result<Vec<u8>, String> {
        let mut lines = text
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'));
        if lines.next() != Some("laser-arm64-words-v1") {
            return Err("unknown literal export format".into());
        }
        for (key, value) in [
            ("entryOffset", self.entry_offset),
            ("codeWords", self.code_words),
            ("frameBytes", self.frame_bytes),
            ("frameAlign", self.frame_align),
        ] {
            if lines.next() != Some(format!("{key} {value}").as_str()) {
                return Err(format!("literal {key} mismatch"));
            }
        }
        let bitmap = self
            .code_bitmap
            .iter()
            .map(|b| if *b { "1" } else { "0" })
            .collect::<Vec<_>>()
            .join(" ");
        if lines.next() != Some(format!("codeBitmap {bitmap}").as_str()) {
            return Err("literal codeBitmap mismatch".into());
        }
        for p in &self.pools {
            if lines.next() != Some(format!("pool {} {} {}", p.name, p.offset, p.bytes).as_str()) {
                return Err("literal pool offsets mismatch".into());
            }
        }
        if lines.next() != Some("words") {
            return Err("expected words delimiter".into());
        }
        let words = lines
            .flat_map(str::split_whitespace)
            .map(word)
            .collect::<Result<Vec<_>, _>>()?;
        if words != self.words {
            return Err("manifest differs from independent literal words".into());
        }
        Ok(words.into_iter().flat_map(u32::to_le_bytes).collect())
    }
}
