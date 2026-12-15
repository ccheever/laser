use super::{
    k,
    limits::{low, position, width},
    message,
};
use std::path::{Path, PathBuf};
#[derive(Clone, Debug, Default)]
pub struct Register {
    pub text: String,
    pub linewise: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHit {
    pub row: usize,
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Debug)]
pub struct Buffer {
    pub lines: Vec<String>,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub register: Register,
    pub search_query: String,
    pub search_hits: Vec<SearchHit>,
    pub(super) m: Vec<u32>,
    pub(super) d: Vec<u8>,
    h: Vec<u8>,
    pub(super) hits: Vec<u32>,
    search_prefix_bytes: usize,
}
impl Default for Buffer {
    fn default() -> Self {
        Self::from_text("", None)
    }
}
impl Buffer {
    pub fn from_text(text: &str, path: Option<PathBuf>) -> Self {
        let mut m = vec![0; 2576];
        let mut d = vec![0; width(text.len() + 1) as usize];
        assert!(k::vim_load(text.as_bytes(), &mut m, &mut d).unwrap());
        let mut ret = Self {
            lines: vec![],
            path,
            dirty: false,
            register: Register::default(),
            search_query: String::new(),
            search_hits: vec![],
            m,
            d,
            h: vec![],
            hits: vec![],
            search_prefix_bytes: 0,
        };
        ret.publish();
        ret
    }
    fn publish(&mut self) {
        let n = self.m[0] as usize;
        self.lines.resize_with(self.m[1] as usize, String::new);
        for (line, bytes) in self
            .lines
            .iter_mut()
            .zip(self.d[..n.saturating_sub(1)].split(|c| *c == 255))
        {
            if line.as_bytes() != bytes {
                *line = String::from_utf8(bytes.to_vec()).unwrap()
            }
        }
        self.dirty = k::vim_saved(&mut self.m, false).unwrap();
        self.refresh_search()
    }
    fn complete(
        m: &mut [u32],
        write: bool,
        p: &Path,
        e: Option<std::io::Error>,
    ) -> Result<(), String> {
        let path = p.to_string_lossy();
        let why = e.as_ref().map(ToString::to_string).unwrap_or_default();
        let mut b = vec![0; path.len() + why.len() + 16];
        let n = k::vim_complete(
            m,
            write,
            e.is_none(),
            false,
            path.as_bytes(),
            why.as_bytes(),
            &mut b,
        )
        .unwrap();
        assert_ne!(n, 0);
        if n == 1 {
            Ok(())
        } else {
            b.truncate(n as usize);
            Err(String::from_utf8(b).unwrap())
        }
    }
    pub fn open_file(p: &Path) -> Result<Self, String> {
        let content = if k::vim_file(false, p.exists(), false).unwrap() == 1 {
            let read = std::fs::read_to_string(p);
            Self::complete(
                &mut [],
                false,
                p,
                read.as_ref()
                    .err()
                    .map(|e| std::io::Error::other(e.to_string())),
            )?;
            read.unwrap()
        } else {
            String::new()
        };
        Ok(Self::from_text(&content, Some(p.to_owned())))
    }
    pub(super) fn document(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut ends = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            bytes.extend_from_slice(line.as_bytes());
            ends.push(width(bytes.len()));
        }
        let mut d = vec![0; width(bytes.len() + ends.len()) as usize];
        let n = k::vim_import(&bytes, &ends, &mut d).unwrap();
        assert_eq!(n as usize, d.len());
        d
    }
    pub(super) fn matches(&self) -> Vec<u32> {
        self.search_hits
            .iter()
            .flat_map(|h| [position(h.row), position(h.start), position(h.end)])
            .collect()
    }
    fn sync(&mut self) {
        let d = self.document();
        self.m[0] = width(d.len());
        self.m[1] = width(self.lines.len());
        self.d = d;
    }
    fn bytes(&self, nl: bool) -> Vec<u8> {
        let mut d = self.document();
        if d.is_empty() {
            d.push(255)
        }
        let mut b = vec![0; d.len()];
        let n = k::vim_save(&d, width(d.len()), nl, &mut b).unwrap();
        assert_ne!(n, u32::MAX, "save refused");
        b.truncate(n as usize);
        b
    }
    pub fn save(&mut self, target: Option<&Path>) -> Result<String, String> {
        let p = match k::vim_file(true, target.is_some(), self.path.is_some()).unwrap() {
            1 => target.unwrap().to_owned(),
            2 => self.path.clone().unwrap(),
            _ => return Err(message(6, "", 0, 0)),
        };
        let bytes = self.bytes(true);
        let result = std::fs::write(&p, &bytes);
        Self::complete(&mut self.m, true, &p, result.err())?;
        self.dirty = k::vim_saved(&mut self.m, false).unwrap();
        self.path = Some(p.clone());
        Ok(message(
            17,
            &p.to_string_lossy(),
            self.lines.len(),
            bytes.len(),
        ))
    }
    pub fn text(&self) -> String {
        String::from_utf8(self.bytes(false)).unwrap()
    }
    pub fn line(&self, r: usize) -> &str {
        match k::vim_line_index(position(r), width(self.lines.len())).unwrap() {
            u32::MAX => "",
            i => &self.lines[i as usize],
        }
    }
    pub fn line_char_len(&self, r: usize) -> usize {
        k::vim_chars(self.line(r).as_bytes()).unwrap() as usize
    }
    pub fn clamp_pos(&self, r: usize, c: usize, insert: bool) -> (usize, usize) {
        let n = width(self.lines.len());
        let v = k::vim_clamp(
            position(r),
            position(c),
            n,
            width(self.line_char_len(r.min(n.saturating_sub(1) as usize))),
            insert,
        )
        .unwrap();
        ((v >> 32) as usize, low(v) as usize)
    }
    pub(super) fn call_edit(
        &mut self,
        op: u32,
        r: usize,
        c: usize,
        er: usize,
        ec: usize,
        flags: u32,
        s: &str,
    ) -> (usize, usize) {
        self.sync();
        let n = self.m[0] as usize;
        let total = width(n + self.m[7] as usize + s.len() + 2) as usize;
        if self.d.len() < total {
            self.d.resize(total, 0)
        }
        if self.h.len() < total {
            self.h.resize(total, 0)
        }
        let mut tmp = vec![0; n + 1];
        assert!(k::vim_edit(
            &mut self.m,
            &mut self.d,
            &mut self.h,
            &mut tmp,
            op,
            position(r),
            position(c),
            position(er),
            position(ec),
            flags,
            s.as_bytes()
        )
        .unwrap());
        if self.m[10] != 0 {
            tmp.truncate(self.m[11] as usize);
            self.register = Register {
                text: String::from_utf8(tmp).unwrap(),
                linewise: self.m[10] == 2,
            }
        }
        if self.m[12] == 1 {
            self.publish()
        }
        (self.m[8] as usize, self.m[9] as usize)
    }
    pub fn insert_text(&mut self, r: usize, c: usize, s: &str) {
        self.call_edit(1, r, c, 0, 0, 0, s);
    }
    pub fn insert_newline(&mut self, r: usize, c: usize) {
        self.call_edit(2, r, c, 0, 0, 0, "");
    }
    pub fn backspace(&mut self, r: usize, c: usize) -> (usize, usize) {
        self.call_edit(3, r, c, 0, 0, 0, "")
    }
    pub fn delete_char(&mut self, r: usize, c: usize) {
        self.call_edit(4, r, c, 0, 0, 0, "");
    }
    pub fn replace_char(&mut self, r: usize, c: usize, s: &str) {
        self.call_edit(5, r, c, 0, 0, 0, s);
    }
    pub fn open_line_below(&mut self, r: usize) {
        self.call_edit(6, r, 0, 0, 0, 0, "");
    }
    pub fn open_line_above(&mut self, r: usize) {
        self.call_edit(7, r, 0, 0, 0, 0, "");
    }
    pub fn yank_range(&mut self, r: usize, c: usize, er: usize, ec: usize, l: bool) -> String {
        let (n, _) = self.call_edit(8, r, c, er, ec, l as u32, "");
        message(15, "", l as usize, n)
    }
    pub fn delete_range(
        &mut self,
        r: usize,
        c: usize,
        er: usize,
        ec: usize,
        l: bool,
        insert: bool,
    ) -> (usize, usize) {
        self.call_edit(9, r, c, er, ec, l as u32 + 2 * insert as u32, "")
    }
    pub fn paste(&mut self, r: usize, c: usize, after: bool) -> (usize, usize) {
        self.call_edit(
            10,
            r,
            c,
            0,
            0,
            self.register.linewise as u32 + 2 * after as u32,
            &self.register.text.clone(),
        )
    }
    pub fn undo(&mut self, r: usize, c: usize) -> Option<(usize, usize)> {
        let pos = self.call_edit(11, r, c, 0, 0, 0, "");
        (self.m[12] == 1).then_some(pos)
    }
    pub fn redo(&mut self, r: usize, c: usize) -> Option<(usize, usize)> {
        let pos = self.call_edit(12, r, c, 0, 0, 0, "");
        (self.m[12] == 1).then_some(pos)
    }
    pub fn set_search(&mut self, q: &str) {
        self.search_query = q.into();
        self.refresh_search()
    }
    pub fn refresh_search(&mut self) {
        self.sync();
        self.hits.resize(width(self.m[0] as usize * 3) as usize, 0);
        let v = k::vim_search(
            &self.d,
            self.m[0],
            self.search_query.as_bytes(),
            &mut self.hits,
        )
        .unwrap();
        assert_ne!(v, u64::MAX, "search refused");
        self.search_prefix_bytes = (v >> 32) as usize;
        self.hits.truncate(low(v) as usize * 3);
        self.search_hits = self
            .hits
            .chunks_exact(3)
            .map(|p| SearchHit {
                row: p[0] as usize,
                start: p[1] as usize,
                end: p[2] as usize,
            })
            .collect();
    }
    pub fn next_search_hit(
        &self,
        r: usize,
        c: usize,
        f: bool,
    ) -> Option<(usize, usize, usize, usize)> {
        let i = k::vim_next(&self.matches(), position(r), position(c), f).unwrap() as usize;
        self.search_hits
            .get(i)
            .map(|h| (h.row, h.start, i + 1, self.search_hits.len()))
    }
    #[cfg(test)]
    fn undo_retained_bytes(&self) -> usize {
        k::vim_retained(&self.m, &self.h).unwrap() as usize
    }
}
#[cfg(test)]
include!(concat!(env!("TEST_DIR"), "/buffer.inc"));
