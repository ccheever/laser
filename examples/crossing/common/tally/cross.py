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
    if len(words) != 242 or len(other) != 11:
        raise ValueError(f"{layout}: unexpected update length")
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

open Bulk
theorem blocks : Blocks img := by
  constructor
  · intro s l; simp only [At,probe,Pause.Point.run,mark];rfl
  · intro s l; simp only [At,probe,Pause.Point.run,mark];rfl
  · intro s l; simp only [At,probe,Pause.Point.run,mark];rfl
  · simp only [Fin.forall_fin_succ,Fin.forall_fin_zero, and_true,Fin.val_succ,Fin.val_zero]
    repeat' apply And.intro
    all_goals intro s l; simp only [At,probe,Pause.Point.run,mark];rfl
#print axioms blocks
theorem dispatch : Entry img := by
  intro s l; simp only [Pause.Point.run,mark];rfl
#guard Samples.grid img peer
#guard Samples.early img
#guard Samples.wrongKey img

theorem wrongBranch : ¬ Blocks {{img with words := img.words.set 86 0x54fff960}} := by
  intro v
  let s := {{Samples.source 16 77 with r := Lap.change (Samples.source 16 77).r 8 2}}
  have bad := congrArg (fun p => p.1.map Pause.Point.pc) (v.exit s Samples.data)
  simp only [s,probe,Pause.Point.run,mark] at bad
  change some (img.pc 87) = some (img.pc 33) at bad
  exact absurd bad (by decide +kernel)

theorem wrongLoad : ¬ Blocks {{img with words := img.words.set 35 0xb85f412b}} := by
  intro v
  let s := {{Cross.Checks.start 8 with r := Lap.change (Cross.Checks.start 8).r 9 116}}
  have bad := congrArg (fun p => p.1.map (fun x => x.data.events.head?))
    (v.cells 0 s Cross.Checks.prior)
  simp only [s,probe,Pause.Point.run,mark] at bad
  change some (some (Lap.Event.write 528 1)) =
    some (some (Lap.Event.write 516 0)) at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongBranch
#print axioms wrongLoad

theorem wrongEntry : ¬ Entry {{img with words := img.words.set 2 0x540001a2}} := by
  intro e
  let s := {{Cross.Checks.start 64 with r := Lap.change (Cross.Checks.start 64).r 4 4}}
  have bad := congrArg (Option.map Pause.Point.pc) (e s Cross.Checks.prior)
  simp only [s,Pause.Point.run,mark] at bad
  change some (img.pc 30) = some (img.pc 7) at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongEntry
#guard Samples.edges img
#guard Samples.exchanged img

theorem wrongOrder : ¬ Blocks {{img with words := (img.words.set 35 0xb85f812b).set 47 0xb85f012b}} := by
  intro v
  let s := {{Samples.source 8 77 with r := Lap.change (Samples.source 8 77).r 9 116}}
  have bad := congrArg (fun p => p.1.map (fun x => x.data.events[2]?))
    (v.cells 0 s Samples.data)
  simp only [s,probe,Pause.Point.run,mark] at bad
  change some (some (Lap.Event.read 108)) = some (some (Lap.Event.read 100)) at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongOrder
#guard Samples.high img peer

theorem updates : Matches img peer := matchUpdates dispatch blocks kernel other
#print axioms dispatch
#print axioms updates
end Build{layout}
"""


def live_image(exe, build, info, previous):
    if json.loads(json.dumps(capture(exe, build))) != info:
        raise ValueError(f"{exe}: producer record mismatch")
    if capture_prior(exe) != previous:
        raise ValueError(f"{exe}: call record mismatch")


def placements(rows):
    if [name for name, _, _ in rows] != ["A", "B"]:
        raise ValueError("expected placements A and B")
    for field, values in (
        ("image", {info["image"] for _, info, _ in rows}),
        ("body", {info["body"][0] for _, info, _ in rows}),
        ("add_counts", {prev["packet"]["add_counts"][0] for _, _, prev in rows}),
    ):
        if len(values) != 2:
            raise ValueError(f"expected distinct {field} placements")


def check(binaries):
    root = HERE / "results"
    builds = json.loads((root / "build.json").read_text())
    src = """import Cross
import Walking
import Bulk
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
#print axioms Cycle.resume
#print axioms Cycle.span
#print axioms Scatter.Arguments.preserve
#print axioms Walking.sameUpdates
#print axioms Bulk.classified
#print axioms Bulk.complete
#print axioms Bulk.grouped
#print axioms Bulk.below
#print axioms Bulk.through
#print axioms Bulk.matchUpdates
#print axioms Bulk.Samples.witness
#print axioms Bulk.Samples.special
#print axioms Bulk.Samples.addressWidth
#print axioms Cross.routes
#print axioms Cross.Checks.extras
#print axioms Cross.Checks.declined
#print axioms Cross.combined
#print axioms Cross.transaction
#print axioms Cross.Checks.witnesses
#guard Cross.Checks.respects
"""
    rows = list(records(root, False))
    placements(rows)
    for layout, info, previous in rows:
        if binaries is not None:
            live_image(binaries / layout, builds[layout], info, previous)
        src += proof(layout, info["body"], previous["packet"]["add_counts"])
    audits, guards = src.count("#print axioms "), src.count("#guard ")
    if (audits, guards) != (65, 35):
        raise ValueError(f"unexpected check inventory: {audits} theorems, {guards} guards")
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

        compile_module("Bulk")
        tmp = out / "Joins.lean"
        audit_probe(lean, tmp)
        tmp.write_text(src)
        audit(lean(tmp), audits)
        print("Two", "live" if binaries else "recorded", f"images, {audits} axiom audits, {guards} guards")


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit("usage: cross.py [directory-with-A-and-B]")
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
