"""Replay a shared internal boundary on both linked packet update layouts."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

from producer import HERE, capture, records
from cuts import audit, audit_probe


def proof(layout, body):
    pc, words = body
    assert len(words) == 242
    return f"""
namespace Build{layout}
def img : Rows.Image := ⟨{pc},{[int(w, 16) for w in words]}⟩

theorem entry : Cross.Arrive img := by
  intro s l
  simp only [Pause.Point.run, Cross.mark]
  rfl

theorem initOK : Cross.Prepare img := by
  intro s l
  simp only [Pause.Point.run, Cross.mark]
  rfl

theorem tailOK : Cross.Continue img := by
  intro s l n
  simp only [Pause.Point.run, Cross.atGuard, Cross.mark]
  rfl

theorem firstWrite {{s : Route.State}} {{l : Lap.Log}} (h : Cross.Takes s.r) (ok : Lap.Rights s.r l.mem) :
    Pause.Meets (Cross.block img) (Cross.policy img) (Cross.mark img 1 s l) 21
      (Cross.Commit img s.r l) :=
  Cross.transaction entry initOK tailOK h ok

#print axioms entry
#print axioms initOK
#print axioms tailOK
#print axioms firstWrite
#guard Cross.Checks.strong img
#guard Cross.Checks.alternatives img
#guard Cross.Checks.trace img 8
#guard Cross.Checks.trace img 64
#guard Cross.Checks.live img
#guard Cross.Checks.changed img
end Build{layout}
"""


def check(binaries):
    root = HERE / "results"
    builds = json.loads((root / "build.json").read_text())
    src = """import Cross
set_option maxRecDepth 11000
set_option maxHeartbeats 2400000
#print axioms Pause.sound
#print axioms Pause.link
#print axioms Cross.routes
#print axioms Cross.Checks.extras
#print axioms Cross.Checks.declined
#print axioms Cross.combined
#print axioms Cross.transaction
#print axioms Cross.Checks.witnesses
#guard Cross.Checks.respects
"""
    for layout, info, _ in records(root, False):
        if binaries is not None:
            actual = capture(binaries / layout, builds[layout])
            assert json.loads(json.dumps(actual)) == info
        src += proof(layout, info["body"])
    assert src.count("#guard ") == 13
    with TemporaryDirectory() as path:
        out = Path(path)

        def lean(*args):
            try:
                return sp.check_output(
                    ["lean", "-j2", "-M1400", "-DwarningAsError=true", *args],
                    env=dict(os.environ, LEAN_PATH=path), cwd=HERE, text=True, stderr=sp.STDOUT)
            except sp.CalledProcessError as err:
                print(err.output[:1400])
                raise

        def compile_module(name):
            dest = out / (name + ".olean")
            if dest.exists():
                return
            source = next(d / (name + ".lean") for d in [HERE, HERE.parent]
                          if (d / (name + ".lean")).is_file())
            for line in source.read_text().splitlines():
                if line.startswith("import "):
                    compile_module(line.split()[1])
            lean("-R", source.parent, "-o", dest, source)

        compile_module("Cross")
        tmp = out / "Joins.lean"
        audit_probe(lean, tmp)
        tmp.write_text(src)
        audit(lean(tmp), 16)
        print("Two", "live" if binaries else "recorded", "images, 16 axiom audits, 13 guards")


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit("usage: cross.py [directory-with-A-and-B]")
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
