//! K offsets and generated Beam offsets live in different text buffers.
//! @ref LLP 0034.004#two-experiments-that-can-ship-separately — keep the
//! original lexical parent even for statements split across multiple lines.
use super::Line;
use crate::Span;

#[derive(Clone, Debug)]
pub struct Origin {
    pub line: usize,
    pub span: Span,
    pub parent: Option<usize>,
    pub declaration: Option<usize>,
    pub expansion: &'static str,
}

#[derive(Clone, Debug, Default)]
pub struct SourceMap {
    pub source: String,
    pub membership_warnings: Vec<(Span, String)>,
    lines: Vec<Origin>,
    entries: Vec<(u32, u32, Origin)>,
    pub beam_fragment: Option<(u32, String)>,
}

impl SourceMap {
    /// @ref LLP 0043.009#revision-after-review — the bundled declaration
    /// is already in the lowered syntax. Its byte offsets are unchanged.
    pub fn verbatim(source: &str) -> Self {
        let mut map = Self {
            source: source.into(),
            ..Self::default()
        };
        let mut start = 0;
        for (i, text) in source.split_inclusive('\n').enumerate() {
            let end = start + text.len() as u32;
            let line = Origin {
                line: i + 1,
                span: Span::new(start, end),
                parent: None,
                declaration: None,
                expansion: "verbatim",
            };
            map.lines.push(line.clone());
            map.entries.push((start, end, line));
            start = end;
        }
        map
    }

    pub(super) fn new(source: &str, rows: &[Line<'_>]) -> Self {
        let mut lines = Vec::with_capacity(rows.len());
        let mut parents = Vec::new();
        let mut cursor = 0;
        let mut membership_warnings = vec![];
        // Capture once, before chains and owners expand physical lines.
        for (row, raw) in rows.iter().zip(source.split_inclusive('\n')) {
            let end = raw.trim_end_matches(['\r', '\n']).len();
            let start = end - raw[..end].trim_start_matches([' ', '\t']).len();
            if !row.tokens.is_empty() || row.machine.is_some() {
                parents.truncate(row.depth);
            }
            let span = Span::new((cursor + start) as u32, (cursor + end) as u32);
            membership_warnings.extend(row.notices.iter().map(|s| (span, s.clone())));
            lines.push(Origin {
                line: row.number,
                span,
                parent: parents.last().copied(),
                declaration: None,
                expansion: "statement",
            });
            if !row.tokens.is_empty() || row.machine.is_some() {
                parents.push(row.number);
            }
            cursor += raw.len();
        }
        Self {
            source: source.to_owned(),
            membership_warnings,
            lines,
            entries: Vec::new(),
            beam_fragment: None,
        }
    }

    pub(super) fn mark(&mut self, offset: usize, row: &Line<'_>) {
        if let Some(origin) = self.line(row.number) {
            let mut origin = origin.clone();
            origin.declaration = row.declaration;
            origin.expansion = if row.tokens.iter().any(|t| t.starts_with("__kfa_")) {
                "fixed_arena"
            } else if row.declaration.is_some() || row.tokens.iter().any(|t| t.starts_with("__k")) {
                "owner"
            } else {
                "statement"
            };
            self.entries.push((offset as u32, offset as u32, origin));
        }
    }

    pub fn line(&self, n: usize) -> Option<&Origin> {
        self.lines.get(n.checked_sub(1)?)
    }

    pub(super) fn finish_row(&mut self, end: usize) {
        if let Some(entry) = self.entries.last_mut() {
            entry.1 = end as u32;
        }
    }

    // @ref LLP 0037.002#a-read-through-the-output-parameter — header and
    // block spans may cross multiple rows. Attribute only the starting
    // token, and never inherit a previous line across synthetic gaps.
    pub fn statement_at(&self, start: u32) -> Option<&Origin> {
        self.row_at(start).filter(|o| o.expansion == "statement")
    }

    /// @ref LLP 0038.007#entry-diagnostics — include mapped expansions,
    /// but never extend a row through a gap between generated statements.
    pub fn row_at(&self, start: u32) -> Option<&Origin> {
        let i = self.entries.partition_point(|(offset, ..)| *offset <= start);
        let (_, end, origin) = self.entries.get(i.checked_sub(1)?)?;
        (start < *end).then_some(origin)
    }

    /// A shared synthetic helper at the start of a file has no single origin.
    pub fn origin(&self, generated: Span) -> Option<&Origin> {
        if self.beam_fragment.as_ref().is_some_and(|(offset, _)| generated.start >= *offset) {
            return None;
        }
        let i = self
            .entries
            .partition_point(|(offset, ..)| *offset <= generated.start);
        self.entries.get(i.checked_sub(1)?).map(|(_, _, o)| o)
    }

    pub fn generated_lines(&self, beam: &str, line: usize) -> Vec<u32> {
        let mut start = 0;
        let mut result = Vec::new();
        for (i, raw) in beam.split_inclusive('\n').enumerate() {
            if self
                .origin(Span::new(start, start))
                .is_some_and(|o| o.line == line)
            {
                result.push(i as u32 + 1);
            }
            start += raw.len() as u32;
        }
        result
    }
}
