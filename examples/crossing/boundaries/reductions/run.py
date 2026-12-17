"""Reuse the two real Ibex3 corpora and the pinned scalar reference."""
import json
from pathlib import Path
import re
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"extent"))
import vectors as v

PIN = "50b85f3ea7be57a1d49d9857640cffc0d91942ee43c027793f6f6639e8e0df3c"


def build(w):
    w.mkdir()
    scalar = v.build(w, PIN)
    previous = (w/"words.lsrk").read_text()
    simd = (HERE/"words.lsrk").read_text()
    assert previous.splitlines()[2:] == simd.splitlines()[2:]
    grouped = simd.replace("(a|b)|(c|d)", "(a|c)|(b|d)")
    for arm, source in [("whole", previous), ("simd", simd), ("reduced", grouped)]:
        (w/"words.lsrk").write_text(source)
        receipt = scalar if arm == "whole" else v.select(w, arm, PIN)
        m = receipt["caller_model"]
        assert m["reference"]["pinned"] and m["reference"]["id"] == PIN
        assert len(m["model_equalities"]) == 2 and not receipt["linked_verified"]
        unit = json.loads((w/arm/"words.selection.json").read_text())
        assert unit.get("regrouped_proofs", []) == (["joined"] if arm == "simd" else [])
        assert len(m.get("reductions", [])) == int(arm == "reduced")
        start = time.monotonic()
        v.prove(w, arm)
        print(arm, "build ms", receipt["elapsed_ms"], "consumer ms", round((time.monotonic()-start)*1000))
    observe(w)
    (w/"words.lsrk").write_text(previous)
    v.link(w, extra=True, tuned=True, regroup=True)


def observe(w):
    """Only the zero test consumes this alternate result. Never emit it."""
    proof = (HERE/"Observe.lean").read_text()
    asm = next(s[3:] for s in proof.splitlines() if s.startswith("-- ldp "))
    text = subprocess.check_output(["llvm-mc", "-triple=aarch64", "--show-encoding"],
                                   input=asm.replace(" / ", "\n")+"\n", text=True)
    encoded = [int.from_bytes(bytes(int(n, 16) for n in row.split(",")), "little")
               for row in re.findall(r"encoding: \[([^]]+)\]", text)]
    assert len(encoded) == 4
    assert "code := ["+", ".join(f"0x{op:08x}" for op in encoded)+"]" in proof
    check = w/"Observe.lean"
    check.write_text((w/"simd.lean").read_text()+proof)
    log = v.study.command(["lean", "-DwarningAsError=true", check], HERE.parents[3]/"lean/LaserCheck")
    assert "sorryAx" not in log
    for name in ("decisions", "counted", "cleared", "correct"):
        assert "Ibex.Observation."+name+"'" in log
    print(log.splitlines()[-1])


def measure(w):
    common = None
    for arm in ("simd", "reduced"):
        name = arm+"_value_tally"
        _, expected = v.inspect(w, arm+"/lib.a", name)
        if common is not None:
            assert common == expected
        common = expected
        positions = set()
        for i in range(4):
            addr, words = v.inspect(w, w/f"order{i}", name)
            assert words == expected
            positions.add(addr)
        assert len(positions) > 1
        print(arm, len(common), "words", sorted(positions))
    v.measure(w, extra=True, tuned=True, regroup=True)


def results(path):
    ratios = ["simd/"+arm for arm in ("reduced", "whole", "free", "flat", "matched", "inline",
                                      "ship", "horizontal", "across", "fixed", "paired")]
    v.summary.joint.summarize(path, ("app", "case"), ratios, 48, 12, cases=2)


if __name__ == "__main__":
    if not __debug__:
        sys.exit("enable assertions")
    if len(sys.argv) == 1:
        results(HERE/"samples.csv")
    else:
        w = Path(sys.argv[2]).resolve()/"reductions"
        if sys.argv[1] == "build":
            build(w)
        elif sys.argv[1] == "observe":
            observe(w)
        elif sys.argv[1] == "measure":
            measure(w)
            results(w/"samples.csv")
        else:
            sys.exit("expected build, observe or measure and a study directory")
