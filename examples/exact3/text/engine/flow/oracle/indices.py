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
         + s[s.index("    #[inline]\n    pub fn byte(&self"):])
    s = (s[:s.index("impl ItemKind {")] + (adapter / "access.rs").read_text()
         + s[s.index("#[derive(Clone, Debug, PartialEq)]\npub struct Item {"):])
    s = (s[:s.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n#[repr(u8)]")]
         + s[s.index("/// Rare out-of-band"):])
    s = s[:s.index("const TAG_SHIFT")] + "impl Cell {\n" + s[s.index("    #[inline(always)]\n    pub fn byte(self)"): ]
    assert s.endswith(tests)
    items.write_text(s)
