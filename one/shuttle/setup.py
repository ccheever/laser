"""A folder for each who takes part: setup.py SEALED TO SIDE NAME ...

SEALED is the task as its author handed it in, TO a folder outside of this repository, SIDE is a, b or r, and each NAME becomes a folder in TO. It holds the task, the specification, the speed test
with the reference as an object, a page of advice, the small example, and for Laser the compiler. Neither the model nor the judge's test, nor the list of mistakes, nor any word about other sides."""
import re
import shutil
import subprocess as sp
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
COMMIT = {"a": "4ccd405dba", "b": "91c3479d65"}
VERUS = "/Users/Shared/dye-tools/verus/verus"                # a copy, so that its path leads nobody into this repository
MORE = {
    "laser": """* `LASER.md` is a page of advice for this kind of task, and `example/` is a
  small library that is finished and shown.
* Laser is new, and you haven't seen it before. `r/README.md` is its guide,
  `r/laser.py` its compiler, with a prover, and `r/std` its library. Don't
  change anything in `r/`, and don't read the compiler. If the guide doesn't
  say something, note that in `NOTES.md`.
* Set `LASER_CACHE` to a folder in here.""",
    "rust": f"""* `RUST.md` is a page of advice for this kind of task, and `example/` is a
  small library that is finished and shown.
* In this folder `rustc`, `cargo` and `clippy-driver` are those of Rust 1.100.1.
  Kani 0.68.0 is there as `kani` and `cargo kani`, and Verus 0.2026.12.27 as
  `{VERUS}`.""",
}
BUDGET = """
## Budget

You can spend $12 at list prices on all that you read, think and write. That
is about 100 calls of tools for most who do such a task. Whoever has used it
up is stopped, and then what is in the folder counts. So have something there
that can be handed in as soon as you can, and hand in when all three
requirements are met. If the judge's comparison finds something wrong after
that, you hear what it printed and can repair it.
"""


def main(sealed, to, side, *names):
    sealed, to, rust = Path(sealed), Path(to), side == "r"
    for name in names:
        f = to / name
        f.mkdir(parents=True)
        text = (sealed / "TASK.md").read_text()
        for word, by in (("LANGUAGE", "Rust" if rust else "Laser"), ("FILE", "shuttle.rs" if rust else "shuttle.lsr"), ("MORE", MORE["rust" if rust else "laser"])):
            assert "{%s}" % word in text
            text = text.replace("{%s}" % word, by)
        (f / "TASK.md").write_text(text + BUDGET)
        for x in "SPEC.md", "speed.py":
            shutil.copy(sealed / x, f)
        sp.run(["clang", "-O3", "-mcpu=native", "-c", sealed / "reference.c", "-o", f / "reference.o"], check=True)
        if rust:
            shutil.copy(sealed / "RUST.md", f)
            shutil.copytree(sealed / "example", f / "example")
            notes = f / "example/NOTES.md"                   # its author had another version by default. It passes with this one, too
            notes.write_text(notes.read_text().replace("(1.97.0)", "(1.100.1)"))
            (f / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.100.1"\n')
            continue
        page = (HERE / "LASER.md").read_text()               # what stands in braces is about commands that A doesn't have
        (f / "LASER.md").write_text(re.sub(r"\{([^}]*)\}", r"\1" if side == "b" else "", page))
        shutil.copytree(HERE / "example", f / "example")
        sp.run([sys.executable, "-B", HERE / "laser_for.py", COMMIT[side], f], check=True)


main(*sys.argv[1:])
