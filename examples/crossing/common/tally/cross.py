"""Replay internal joins and loops on linked K and O2 packet updates."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

from producer import HERE, capture, capture_prior, records
from cuts import audit, audit_probe


def proof(layout, body, peer):
    pc, words = body
    entry, other = peer
    assert len(words) == 242 and len(other) == 11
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
def peer : Rows.Image := ⟨{entry},{[int(w, 16) for w in other]}⟩

open Walking
theorem kernel : Kernel img := by
  constructor <;> intros <;> simp only [probe,krun,Pause.Point.run,mark] <;> rfl
theorem other : Other peer := by
  constructor <;> intros <;> simp only [probe,orun,Pause.Point.run,mark] <;> rfl
theorem equal : Agrees img peer := agree kernel other

theorem wrongK : ¬ Kernel {{img with words := img.words.set 99 0x54ffff02}} := by
  intro v
  have bad := congrArg (Option.map Pause.Point.pc) (v.back (seed (Checks.input 2 77)) (Checks.history 1))
  change some (img.pc 100) = some (img.pc 91) at bad
  exact absurd bad (by decide +kernel)
theorem wrongO : ¬ Other {{peer with words := peer.words.set 8 0x14000001}} := by
  intro v
  have bad := congrArg (Option.map Pause.Point.pc) (v.back (Checks.input 2 99) (Checks.history 1))
  change none = some (peer.pc 1) at bad
  exact absurd bad (by decide +kernel)

theorem wrongSelect : ¬ Kernel {{img with words := img.words.set 92 0x6b0a015f}} := by
  intro v
  let first := fun x : Option (Pause.Point Lap.Log) => x.map (fun y => y.data.events.head?)
  have bad := congrArg first (v.load (seed (Checks.input 2 77)) (Checks.history 1))
  change some (some (Lap.Event.write 2048 1)) = some (some (Lap.Event.write 2052 0xffffffff)) at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongSelect
#print axioms wrongK
#print axioms wrongO
#print axioms kernel
#print axioms other
#print axioms equal
#guard Checks.grid img peer
#guard Checks.varied img peer
#guard Checks.ordered img
#guard Checks.early img peer
#guard Checks.invalid img peer
end Build{layout}
"""


def check(binaries):
    root = HERE / "results"
    builds = json.loads((root / "build.json").read_text())
    src = """import Cross
import Walking
set_option maxRecDepth 11000
set_option maxHeartbeats 2400000
#print axioms Pause.sound
#print axioms Pause.link
#print axioms Cycle.measured
#print axioms Cycle.run
#print axioms Walking.certify
#print axioms Walking.accounting
#print axioms Walking.tail
#print axioms Walking.peer
#print axioms Walking.agree
#print axioms Walking.Checks.noZero
#print axioms Walking.Checks.adjacent
#print axioms Walking.Checks.inflated
#print axioms Cross.routes
#print axioms Cross.Checks.extras
#print axioms Cross.Checks.declined
#print axioms Cross.combined
#print axioms Cross.transaction
#print axioms Cross.Checks.witnesses
#guard Cross.Checks.respects
"""
    for layout, info, previous in records(root, False):
        if binaries is not None:
            actual = capture(binaries / layout, builds[layout])
            assert json.loads(json.dumps(actual)) == info
            assert capture_prior(binaries / layout) == previous
        src += proof(layout, info["body"], previous["packet"]["add_counts"])
    assert src.count("#guard ") == 23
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
        compile_module("Walking")
        tmp = out / "Joins.lean"
        audit_probe(lean, tmp)
        tmp.write_text(src)
        audit(lean(tmp), 38)
        print("Two", "live" if binaries else "recorded", "images, 38 axiom audits, 23 guards")


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit("usage: cross.py [directory-with-A-and-B]")
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
