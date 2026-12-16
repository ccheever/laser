"""Substitute only bodies with matching K evidence and keep the Rust assertions."""
from pathlib import Path

adapter = Path(__file__).parent / "adapter"


def whitespace():
    # The lead's portable benchmark includes only the small-input adapter.
    # The actual crate links both sessions and can lend larger inputs in parts.
    small = (adapter / "whitespace.rs").read_text()
    start = small.index("    let src = text.as_bytes();")
    wide = (adapter / "windows.rs").read_text()
    return small[:start] + """    if text.len() > i32::MAX as usize {
        return collapse_windows(text, 64 * 1024);
    }
""" + small[start:] + "\n" + wide


def stage(engine):
    ws = engine / "whitespace.rs"
    raw = ws.read_text()
    ws.write_text(raw[:raw.index("pub fn collapses(")]
                  + whitespace()
                  + raw[raw.index("pub fn phase_one("):raw.index("/// `phase_one`")]
                  + (adapter / "phase.rs").read_text()
                  + raw[raw.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]"):raw.index("pub fn phase_two(")]
                  + raw[raw.index("#[test]"):])
    items = engine / "items.rs"
    raw = items.read_text()
    tests = raw[raw.index("#[cfg(test)]"):]
    raw = raw.replace("#[derive(Clone, Default)]\npub struct Items",
                      (adapter / "collector.rs").read_text() + "\n#[derive(Default)]\npub struct Items")
    raw = (raw[:raw.index("    utf16: OnceCell")] + "    collector: Collector,\n"
           + raw[raw.index("}\nimpl core::fmt::Debug for Items"):])
    raw = raw.replace("    items: crate::work::Parts<Item>,\n", "")
    raw = raw.replace('.field("items", &self.items)', '.field("items", &self.items())')
    raw = raw.replace("self.iter().cloned().collect()", "Vec::new()")
    raw = raw.replace("self.items.iter()", "self.items().iter()")
    raw = raw.replace("self.releases = Some(releases);",
                      "assert!(self.collector.0.borrow_mut().attach(0, 0).unwrap());\n        self.releases = Some(releases);")
    raw = (raw[:raw.index("    pub fn utf16_offset(")] + (adapter / "collect.rs").read_text()
           + raw[raw.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n#[repr(u8)]"):])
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
