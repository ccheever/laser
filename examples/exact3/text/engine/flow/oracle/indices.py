from pathlib import Path


def stage(engine):
    adapter = Path(__file__).parent / "adapter"
    ws = engine / "whitespace.rs"
    s = ws.read_text()
    before = s.index("    let mut owner =")
    ws.write_text(s[:before]+(adapter / "clean.rs").read_text()+s[before:])
    items = engine / "items.rs"
    s = items.read_text()
    tests = s[s.index("#[cfg(test)]"):]
    s = (s[:s.index("    /// Single-pass constructor")] + (adapter / "project.rs").read_text()
         + (adapter / "index.rs").read_text()
         + s[s.index("    pub(crate) fn push_raw("):s.index("    /// Builds the O(1)")]
         + s[s.index("    #[inline(always)]\n    pub fn source_start("):s.index("    #[inline(always)]\n    pub fn style(")]
         + s[s.index("    /// Looks up the rare"):s.index("    pub(crate) fn edges_at(")]
         + (adapter / "edges.rs").read_text() + "\n"
         + s[s.index("    #[inline]\n    pub fn byte(&self"):])
    assert s.endswith(tests)
    items.write_text(s)
