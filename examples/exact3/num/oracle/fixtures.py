"""Reuse the pin's input generators verbatim, in sequence, for K assertions."""
import os
import re
from pathlib import Path

root = Path(os.environ["LANE_ROOT"])
src = root / "rust/num/src"
out = root / "scratch"

def instrument(name, hooks):
    text = (src / (name + ".rs")).read_text()
    names = re.findall(r"#\[test\]\s+fn (\w+)\(", text)
    text = text.replace("#[test]", "").replace("use super::{", "use exact_num::{")
    for start, hook in hooks:
        assert text.count(start) == 1, start
        text = text.replace(start, start + "\n" + hook)
    text += "\npub fn run() {\n" + "".join(f'{n}(); println!("pin {n} passed");\n' for n in names) + "}\n"
    (out / (name + ".rs")).write_text(text)

instrument("tests", [
    ("fn check(s: &str) {", "crate::parse_case(s);"),
    ("let threads = std::thread::available_parallelism().map_or(4, |n| n.get());", "let _ = threads; let threads = 1;"),
    ('assert_eq!(css_percent(text), Some(ratio), "{text}");', "crate::css(text);"),
    ('assert_eq!(css_percent(text), None, "{text}");', "crate::css(text);"),
])
