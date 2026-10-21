//! Source files and line tables.

use crate::span::{FileId, Pos, Span};

#[derive(Clone, Debug)]
pub struct SourceFile {
    pub id: FileId,
    /// Path as given on the command line or in the package, used in output.
    pub path: String,
    pub text: String,
    /// Byte offset of the start of each line; `line_starts[0] == 0`.
    line_starts: Vec<u32>,
}

impl SourceFile {
    fn new(id: FileId, path: String, text: String) -> SourceFile {
        let mut line_starts = vec![0u32];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i as u32 + 1);
            }
        }
        SourceFile {
            id,
            path,
            text,
            line_starts,
        }
    }

    /// Line and column of a byte offset. Offsets inside a multi-byte scalar
    /// are rounded down to the scalar's start.
    pub fn pos(&self, offset: u32) -> Pos {
        let line_idx = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let line_start = self.line_starts[line_idx] as usize;
        let end = (offset as usize).min(self.text.len());
        let col = self.text[line_start..end].chars().count() as u32 + 1;
        Pos {
            line: line_idx as u32 + 1,
            col,
        }
    }

    pub fn slice(&self, span: Span) -> &str {
        debug_assert_eq!(span.file, self.id);
        &self.text[span.start as usize..span.end as usize]
    }

    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// The text of one 1-based line without its newline.
    pub fn line_text(&self, line: u32) -> &str {
        let i = (line as usize)
            .saturating_sub(1)
            .min(self.line_starts.len() - 1);
        let start = self.line_starts[i] as usize;
        let end = self
            .line_starts
            .get(i + 1)
            .map(|&s| s as usize - 1)
            .unwrap_or(self.text.len());
        &self.text[start..end.max(start)]
    }
}

/// All files of one compilation, in the order they were added.
#[derive(Clone, Debug, Default)]
pub struct SourceMap {
    files: Vec<SourceFile>,
}

impl SourceMap {
    pub fn new() -> SourceMap {
        SourceMap::default()
    }

    pub fn add(&mut self, path: impl Into<String>, text: impl Into<String>) -> FileId {
        let id = FileId(self.files.len() as u32);
        self.files
            .push(SourceFile::new(id, path.into(), text.into()));
        id
    }

    pub fn get(&self, id: FileId) -> &SourceFile {
        &self.files[id.0 as usize]
    }

    pub fn files(&self) -> &[SourceFile] {
        &self.files
    }

    pub fn pos(&self, file: FileId, offset: u32) -> Pos {
        self.get(file).pos(offset)
    }

    pub fn path(&self, file: FileId) -> &str {
        &self.get(file).path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_count_scalars_not_bytes() {
        let mut sm = SourceMap::new();
        let f = sm.add("a.lsr", "ab\nλx\n");
        assert_eq!(sm.pos(f, 0), Pos { line: 1, col: 1 });
        assert_eq!(sm.pos(f, 2), Pos { line: 1, col: 3 });
        assert_eq!(sm.pos(f, 3), Pos { line: 2, col: 1 });
        // λ is two bytes; the x after it is column 2.
        assert_eq!(sm.pos(f, 5), Pos { line: 2, col: 2 });
        assert_eq!(sm.get(f).line_text(2), "λx");
    }
}
