"""Extract the pinned Rust fixture builders without platform-specific sed."""
from pathlib import Path
import os
import re

out = Path(os.environ["TMPDIR"])
tests = Path("core/tests")


def prefix(name, until, skip):
    source = (tests / (name + ".rs")).read_text()
    before = source[:source.index("\nfn " + until)]
    lines = before[before.index("use ") :].splitlines()
    return "".join(line + "\n" for line in lines if not line.startswith(skip))


(out / "inputs.rs").write_text(prefix("sampling", "track_at_gives", "#[test]"))
(out / "bells_input.rs").write_text(prefix("deadlines", "work_follows_change", "///"))
text = (tests / "track_phase.rs").read_text()
imports = text[text.index("use exact_game_core::data;"):text.index("\n", text.index("use exact_game_core::{Curve"))+1]
bits = text[text.index("trait Bits"):text.index("fn check_retarget")]
start = text.index("fn exact_retargets")
cases = text[start:text.index("#[test]", start)]
cases = cases.replace("(curve: Curve) {", "(bytes:&mut Vec<u8>,curve: Curve) {")
cases = cases.replace("check_retarget(", "check_retarget(bytes,")
durations = re.search(r"^    let durations = (.*)$", text, re.M)[1]
(out / "phase_input.rs").write_text(imports + bits + cases + "const DURATIONS: [u32;6] = " + durations + "\n")
