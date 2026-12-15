"""Reuse the pin's input generators verbatim, in sequence, for K assertions."""
import os
import re
from pathlib import Path

root = Path(os.environ["RUST_TREE"])
src = root / "num/src"
out = Path(os.environ["d"])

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

# Tap the exact failing inputs and widths from the diagnostic assertions.
path = out / "tests.rs"
text, body = path.read_text().split("fn errors_display_and_debug_as_std() {")
body, tail = body.split("\n}", 1)
body, count = re.subn(r'parse_f(32|64)\((.*?)\).unwrap_err\(\)', r'crate::diagnostic(\2, \1)', body)
assert count == 2
path.write_text(text + "fn errors_display_and_debug_as_std() {" + body + "\n}" + tail)

instrument("text_tests", [
    ("fn check64(v: f64) {", """
    crate::case(1,0,v.to_bits(),0,&Shortest(v).to_string());
    crate::case(1,2,v.to_bits(),0,&Exponent(v).to_string());
    crate::case(1,4,v.to_bits(),0,&format!("{:?}",ShortestDebug(v)));
    crate::case(1,4,v.to_bits(),0,&format!("{:#?}",ShortestDebug(v)));
    """),
    ("fn check32(v: f32) {", "crate::case(1,1,v.to_bits() as u64,0,&Shortest32(v).to_string());"),
    ("for frac in 0..=6 {", "crate::case(1,3,v.to_bits(),frac as u64,&Fixed(v,frac).to_string());"),
])

instrument("piece_tests", [
    ("    p.push_to(&mut out);", "    let (tag, value) = p.words(); crate::case(3, 0, value, tag, &out);"),
])
path = out / "piece_tests.rs"
text = path.read_text().replace("crate::", "exact_num::").replace("exact_num::case(", "crate::case(")
text = text.replace("p: impl Piece", "p: impl Piece + crate::Words")
path.write_text(text)

# Route the original macro argument lists through the recorder.
path.write_text(path.read_text().replace("exact_num::text!", "record_text!")
                .replace("exact_num::push_text!", "record_push!"))
js = (src / "js.rs").read_text().split("mod tests {")[1].rsplit("}", 1)[0]
js = js.replace("use super::js;", "use crate::record_js as js;").replace("#[test]", "")
(out / "js_tests.rs").write_text(js + """
pub fn run() {
    prints_as_javascript_does();
    a_tie_takes_the_even_shortest_form();
}
""")
