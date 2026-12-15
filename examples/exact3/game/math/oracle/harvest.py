"""Extract fixture definitions verbatim, so a generator edit cannot go unnoticed."""
import os
from pathlib import Path

src = Path(os.environ["LANE_ROOT"]) / "rust/game/math/tests"
bits = (src / "bits.rs").read_text()
ends = (src / "ends.rs").read_text()
def between(text, left, right):
    return text[text.index(left):text.index(right, text.index(left))]

gen = between(bits, "const EDGES", "fn same_sqrt")
gen += between(bits, "fn normalization_inputs", "#[test]")
gen += "mod ends {\n"
gen += between(ends, "const PAIRS", "fn check_ends").replace("const PAIRS", "pub const PAIRS")
gen += between(ends, "fn next", "#[test]").replace("fn ", "pub fn ")
gen += "}\n"
Path("inputs.rs").write_text(gen)
