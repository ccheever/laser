"""Substitute only bodies with matching K evidence and keep the Rust assertions."""
from pathlib import Path

adapter = Path(__file__).parent / "adapter"


def stage(engine):
    ws = engine / "whitespace.rs"
    raw = ws.read_text()
    ws.write_text(raw[:raw.index("pub fn collapses(")]
                  + (adapter / "whitespace.rs").read_text()
                  + raw[raw.index("pub fn phase_one("):raw.index("pub fn phase_two(")]
                  + raw[raw.index("#[test]"):])
