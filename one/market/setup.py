"""A folder for somebody who takes part: setup.py s|rust FOLDER. It holds the task and the specification, and for S the compiler. Neither the model nor the tests."""
import shutil
import subprocess as sp
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
S = """- S is new, and you haven't seen it before. `r/README.md` is its guide, `r/laser.py` its compiler, and `r/std` its library. Don't change anything in `r/`, and don't read the compiler: if the guide doesn't say it, note that.
- Set `LASER_CACHE` to a folder in here."""
RUST = "- Use `rustc` or `cargo` as you like, with `-C opt-level=3 -C target-cpu=native`. `unsafe` is fine where it is needed for the C function."


def main(what, to):
    to = Path(to)
    to.mkdir(parents=True)
    text = (HERE / "TASK.md").read_text()
    for name, by in (("LANGUAGE", "S" if what == "s" else "Rust"), ("FILE", "market.lsrr" if what == "s" else "market.rs"), ("MORE", S if what == "s" else RUST)):
        text = text.replace("{%s}" % name, by)
    (to / "TASK.md").write_text(text)
    shutil.copy(HERE / "SPEC.md", to)
    if what == "s":
        sp.run(["rsync", "-a", "--exclude", "__pycache__", "--exclude", "tests", "--exclude", ".lake/build/ir", "--exclude", ".lake/build/lib", HERE.parent.parent / "r", to], check=True)


main(*sys.argv[1:])
