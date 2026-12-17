"""Replay the actual executable after the logical iterations experiment."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
U = HERE.parent/"unroll"
BASE = runpy.run_path(str(U/"run.py"))
ENGINE = BASE["study"]
LEAN = HERE.parents[3]/"lean/LaserCheck"


def build(src, flags, out, original=None):
    start = time.monotonic()
    args = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json", "--prove-asm",
            "--codegen-group", "read,words", "--value-calls", "--emit-abi", out,
            "--static-lib", out/"lib.a", *flags]
    p = subprocess.run(args, cwd=src, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(p.stdout+p.stderr)
    receipt = json.loads(p.stdout)
    if original:
        assert (original/"lib.a").read_bytes() == (out/"lib.a").read_bytes()
        link = receipt["caller_model"]["linked_fold"]
        assert not link["checker_soundness_proved"] and not link["call_site_verified"]
        assert not receipt["linked_verified"]
        assert link["range"] == "Fold.Image.no_wrap"
        assert link["window"] == "Fold.Image.transfer_window"
        assert link["words"] > 0 and link["entry_check"] == "Fold.checked"
        print(out.name, "words", link["words"], "image", link["image_blake3"][:12],
              "address", hex(link["address"]), "wall", round(time.monotonic()-start, 2))
    return receipt


def prove(file, sources, name):
    if file.stem in ("partial", "eight", "count"):
        sources = [*sources, HERE/"Refuse.lean"]
    file.write_bytes(b"\n".join(path.read_bytes() for path in sources))
    p = subprocess.run(["lean", "-j2", "-M", "2048", "-DwarningAsError=true", file],
                       cwd=LEAN, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(p.stdout+p.stderr)
    assert name in p.stdout and "sorryAx" not in p.stdout
    print(p.stdout.splitlines()[-1])


def empty(w, earlier):
    exes = [earlier/f"order{i}" for i in range(4)]
    BASE["inspect"](earlier, exes)
    for i, (arm, spec) in enumerate(BASE["SCHEDULES"].items()):
        if arm == "rotate":
            continue
        flags = ["--symbol-prefix", arm+"_", "--asm-only", "words.joined",
                 "--value-result", "read.tally,read.cleared,words.empty",
                 "--require-loop-words", "read.value_tally=words.joined",
                 "--unroll-loop", "read.tally="+spec, "--fixed-view", "read.cleared=4",
                 "--model-reference", "old/read.lsrk", "--require-model-reference-id", BASE["PIN"],
                 "--emit-caller", "read.cleared,ref.read.cleared,read.tally,ref.read.tally",
                 "--require-model-eq", "read.cleared=ref.read.cleared,read.tally=ref.read.tally",
                 "--require-linked-fold", "zero="+str(exes[i%4])]
        m = build(earlier, flags, w/arm, earlier/arm)["caller_model"]
        assert m["reference"]["id"] == BASE["PIN"] and m["reference"]["pinned"]
        assert m["linked_fold"]["observation"] == "zero"
        assert m["linked_fold"]["width"] == int(spec[0])
        assert m["linked_fold"]["split"] == ("+" in spec)
        prove(w/(arm+".lean"), [w/arm/"caller.lean", U.parent/"reference/empty/Emitter.lean",
              U.parent/"extent/Consume.lean", U.parent/"extent/Tally.lean", U/"Use.lean",
              HERE/"Empty.lean"], "checked_empty")
    apps = BASE["apps"](earlier)
    for exe in exes:
        assert len(ENGINE.command([exe, "0", *apps], earlier).splitlines()) == 136
    assert ENGINE.command([earlier/"memory", "0", *apps], earlier) == (earlier/"memory.txt").read_text()


if __name__ == "__main__":
    assert __debug__
    root = Path(sys.argv[1]).resolve()
    work = root/"linked"
    work.mkdir(exist_ok=True)
    empty(work, (root/"unroll").resolve())
