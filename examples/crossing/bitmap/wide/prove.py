"""Reuse the frozen derivation. Only change its local invariant and constants."""
from pathlib import Path
import os
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
base = runpy.run_path(str(HERE.parent/"prove.py"))
LEAN = ["lean", "-j2", "-M", "2048", "-DwarningAsError=true"]


def pixels():
    # Preserve the theorem statement, row tail, list induction and dispatch.
    text = (HERE.parent/"Pixels.lean").read_text()
    first, tail = text.split("theorem four ")
    first = first.replace("count ", "amount 2 ").replace("unfold val word count", "unfold val word amount")
    for old, new in [
        ("120", "16376"), ("bounded ", "fits 2 "), ("simp [lane]", "simp [fieldNat]"),
        ("2*(xs.length-i)", "4*(xs.length-i)"), ("< 256", "< 65536"),
        ("k + 16", "k + 32"), ("k+16", "k+32"),
    ]:
        assert old in tail
        tail = tail.replace(old, new)
    result = first+"theorem four "+tail
    assert result.split("theorem pixels ")[1] == text.split("theorem pixels ")[1]
    return result


def prove(src):
    reject = src.name in ("overflow", "merge")
    shared, sep, _ = base["CARRY"].read_text().partition("theorem forward ")
    assert sep
    entry = (src/"native/caller.lean").read_text()
    (src/"Entry.lean").write_text(entry+"\n"+shared+"end Laser.Machine\n")
    schedule = "Early.lean" if src.name == "early" else "Schedule.lean"
    (src/"Bounds.lean").write_bytes((HERE/"Bounds.lean").read_bytes())
    (src/"Schedule.lean").write_bytes((HERE/schedule).read_bytes())
    (src/"Pixels.lean").write_text(pixels())
    (src/"Checked.lean").write_bytes((HERE/"Checked.lean").read_bytes())
    env = dict(os.environ, LEAN_PATH=str(src), ELAN_TOOLCHAIN=base["TOOL"])
    for stem in ("Entry", "Bounds", "Checked", "Schedule", "Pixels"):
        args = LEAN + ["-o", stem+".olean", stem+".lean"]
        p = subprocess.run(args, cwd=src, env=env, capture_output=True, text=True)
        log = p.stdout + p.stderr
        (src/(stem+".log")).write_text(log)
        if reject and stem == "Pixels":
            if src.name == "merge":
                failed = ("Tactic `rfl` failed", "⊢ finishBlock (applyBlock portable) f w x y z =",
                          "fieldTotal 2 w", "fieldTotal 2 z")
            else:
                failed = ("Tactic `rewrite` failed", "16376", "16384 ≤")
            assert p.returncode and all(s in log for s in failed), log[:500]
            assert "timeout" not in log and "maximum number" not in log
            guard = (HERE/"Wrong.lean").read_text()
            if src.name == "merge":
                guard = guard.replace("16384", "8192")
            (src/"Wrong.lean").write_text(guard)
            subprocess.run(LEAN+["Wrong.lean"], cwd=src, env=env, check=True)
            print(src.name, "rejected and both dispatches returned zero")
            return
        assert not p.returncode, log[:500]
    assert log.strip() == ("'Laser.Machine.Caller.Pixels.pixels' depends on axioms: "
                           "[propext, Classical.choice, Quot.sound]")
    print(src.name, log.strip())


if __name__ == "__main__":
    assert __debug__
    root = Path(sys.argv[1]).resolve()
    for case in ("early", "wide", "split", "overflow", "merge"):
        prove(root/case)
