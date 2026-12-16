"""Substitute only bodies with matching K evidence and keep the Rust assertions."""
from pathlib import Path

adapter = Path(__file__).parent / "adapter"


def stage(engine):
    ws = engine / "whitespace.rs"
    raw = ws.read_text()
    ws.write_text(raw[:raw.index("pub fn collapses(")]
                  + (adapter / "whitespace.rs").read_text()
                  + raw[raw.index("pub fn phase_one("):raw.index("/// `phase_one`")]
                  + (adapter / "meta.rs").read_text() + (adapter / "phase.rs").read_text()
                  + raw[raw.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]"):raw.index("pub fn phase_two(")]
                  + raw[raw.index("#[test]"):])
    items = engine / "items.rs"
    raw = items.read_text()
    tests = raw[raw.index("#[cfg(test)]"):]
    raw = raw.replace("utf16: OnceCell<Vec<(usize, usize)>>", "utf16: OnceCell<Vec<u64>>")
    raw = raw.replace("open: Vec<(NodeKey, bool)>", "open_depth: u32,\n    open: Vec<engine_k::TeInlineOpen>")
    raw = (raw[:raw.index("impl ItemKind {")] + (adapter / "kind.rs").read_text()
           + raw[raw.index("#[derive(Clone, Debug, PartialEq)]\npub struct Item {"):])
    raw = (raw[:raw.index("    pub fn utf16_offset(")] + (adapter / "items.rs").read_text()
           + raw[raw.index("    pub fn push("):raw.index("        match kind {", raw.index("    pub fn push("))]
           + (adapter / "push.rs").read_text() + raw[raw.index("        self.append(kind, s, source, style)"):])
    start = raw.index("    pub fn ch(self)")
    end = raw.index("\n}", start)
    raw = (raw[:start] + "    pub fn ch(self) -> char {\n"
           + "        char::from_u32(engine_k::te_cell_ch(self.ch_and_tag).unwrap()).unwrap()\n    }\n"
           + "".join(f"    pub fn is_{name}(self) -> bool {{\n"
                     f"        engine_k::te_cell_is_{name}(self.ch_and_tag).unwrap()\n    }}\n"
                     for name in ("text", "forced_break", "tab", "soft_hyphen", "empty_inline",
                                  "undecorated_empty", "bidi_control", "atomic", "place",
                                  "outside_line_breaking", "glyphless_interval")) + raw[end:])
    assert raw.endswith(tests)
    items.write_text(raw)
    import runpy
    runpy.run_path(str(adapter.parent / "indices.py"))["stage"](engine)
