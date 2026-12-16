from pathlib import Path


def stage(engine):
    adapter = Path(__file__).parent / "adapter"
    items = engine / "items.rs"
    s = items.read_text()
    marker = "#[derive(Clone, Debug, Default, PartialEq)]\npub struct Flow {"
    assert s.count(marker)==1
    s = s.replace(marker,(adapter/"columns.rs").read_text()+marker.replace("Debug, ",""))
    s = (s[:s.index("    /// Optional per-cell")]+"    columns: MappedColumns,\n"
         +s[s.index("    atomics: Vec<(u32, AtomicCell)>"):])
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
