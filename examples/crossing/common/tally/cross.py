"""Replay public calls, internal joins and loops on linked K and O2 packet updates."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

from producer import HERE, batch, capture, capture_prior, records, transport
from network import lifted
from cuts import audit, audit_probe


def validator_proof(info):
    words = info["laser_validate"][1][81:163]
    return f"""
namespace Validator
open Lanes
set_option maxRecDepth 14000
set_option maxHeartbeats 5000000
def blockCode : List Nat := {[int(w, 16) for w in words]}
def blockAsk : Demand :=
  ⟨16,128,[16,17],0xf00ff,[(16,.upper,span 128 128),(17,.lower,span 128 128)]⟩
theorem blockPass : accepts blockAsk blockCode := by decide +kernel
#print axioms blockPass
{batch(info)}
{transport(info)}
end Validator
"""


def proof(layout, info, peer):
    pc, words = info["body"]
    caller, wrapper = info["laser_outlined"]
    validator, checks = info["laser_validate"]
    entry, other = peer
    if len(words) != 242 or len(other) != 11:
        raise ValueError(f"{layout}: unexpected update length")
    return f"""
namespace Build{layout}
{validator_proof(info)}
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

open Framed
theorem ends : Ends img := by
  constructor <;> intros <;> simp only [Pause.Point.run,mark] <;> rfl
#print axioms ends
#guard Example.check img

theorem switched : ¬ Ends {{img with words := img.words.set 102 0x6cc127e8}} := by
  intro v
  let s := {{Example.caller 77 with r := Stack.pushed (Example.caller 77).r}}
  let l := saved (Example.caller 77).r ⟨Example.ram,Example.prior⟩
  let project : Option Lap.Outcome → Option Route.Word
    | some (.done r _ _) => some (r 40)
    | _ => none
  have bad := congrArg project (v.pop s l 0)
  simp only [s,l,Pause.Point.run,mark] at bad
  change some 0x7654321000000042 = some (0x13579bdf00000041 : Route.Word) at bad
  exact absurd bad (by decide +kernel)

theorem wrongSlot : ¬ Ends {{img with words := img.words.set 100 0xf90000c1}} := by
  intro v
  have bad := congrArg (fun z => (capture z).map (fun x => x.2.mem 4024))
    (v.pop (Example.caller 77) ⟨Example.ram,Example.prior⟩ 0)
  simp only [Pause.Point.run,mark] at bad
  change some 9 = some (0 : Route.Word) at bad
  exact absurd bad (by decide +kernel)
#print axioms switched
#print axioms wrongSlot

theorem wrongSave : ¬ Ends {{img with words := img.words.set 0 0x6dbf27e8}} := by
  intro v
  have bad := congrArg (fun z => z.map (fun y => y.data.mem 4000))
    (v.push (Example.caller 77) ⟨Example.ram,Example.prior⟩)
  simp only [Pause.Point.run,mark] at bad
  change some 0x41 = some (0x42 : Route.Word) at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongSave

theorem wrongLink : ¬ Ends {{img with words := img.words.set 103 0xd65f0260}} := by
  intro v
  have bad := congrArg (fun z => (capture z).map Prod.fst)
    (v.pop (Example.caller 77) ⟨Example.ram,Example.prior⟩ 0)
  simp only [Pause.Point.run,mark] at bad
  change some 1024 = some (77 : Route.Word) at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongLink
#guard Example.ordered img peer
#guard Example.large img
def images : Mapped.Images :=
  ⟨⟨{caller},{[int(w, 16) for w in wrapper]}⟩,⟨{validator},{[int(w, 16) for w in checks]}⟩,img,peer⟩
theorem framed : Framed.Checked img := ⟨ends,dispatch,blocks,kernel⟩
theorem throughReturn :
    Comparison img peer Example.publicArgs Example.ram Example.ram
      (Example.caller 77) (Example.caller 99) Example.prior :=
  Example.witness (Mapped.program images) framed other
#print axioms framed
#print axioms throughReturn
theorem through65 :
    Comparison img peer Example.args65 Example.original65 Example.ram65
      (Example.wide 77) (Example.wide 99) Example.prior :=
  Example.witness65 (Mapped.program images) framed other
#print axioms through65
#guard Example.join65 img peer

namespace Client
open PublicCall Returned
set_option maxHeartbeats 4000000
theorem sites : Sites images := by
  constructor
  · decide
  · exact ⟨by decide,rfl,rfl⟩
  · exact ⟨by decide,rfl,rfl⟩
  all_goals intros; simp only [PublicCall.probe,PublicCall.run,Pause.Point.run,Walking.mark];rfl
#print axioms sites

theorem steps : Returned.Blocks images.validator := by
  constructor
  · decide
  all_goals intros; simp only [atWord,Pause.Point.run,Walking.mark]; rfl
#print axioms steps

theorem emission : Outputs images.validator := by
  constructor <;> intros <;> rfl
#print axioms emission

theorem bundle : PublicCall.Verified images := by
  refine ⟨sites,Validator.linked,Validator.bridge,framed,other,?_,Validator.tooFew⟩
  have eq : Mapped.reject images.validator = Validator.failure := by
    funext k
    cases k <;> rfl
  rw [eq]
  exact Validator.reports
#print axioms bundle

theorem linkedCaller {{r : Route.Regs}} {{l : Lap.Log}}
    (layout : Regions.Layout r)
    (ordinary : ¬Route.low (r 1) < Route.low (r 2) → Producer.All r l.mem → Ordinary r l.mem)
    (lanes : Nat → Lanes.Values) : ∃ out, Judgment images r l lanes out :=
  PublicCall.check bundle layout ordinary lanes
#print axioms linkedCaller

theorem bothCalls {{r : Route.Regs}} {{l : Lap.Log}}
    (layout : Regions.Layout r) (small : ¬Route.low (r 1) < Route.low (r 2) → ¬63 < Route.low (r 2)) :
    Returned.Checked images r l :=
  Returned.publicCall bundle steps emission layout small
#print axioms bothCalls

theorem everyNine (l : Lap.Log) : Returned.Checked images Example.publicArgs l :=
  bothCalls Example.layout (by intro;decide)
#print axioms everyNine

theorem wrongTarget : ¬Sites {{images with caller := Returned.Test.replace images.caller 31 0x94000000}} := by
  intro h
  have bad := congrArg (fun e => match e with
    | some (Route.Op.call dst) => dst
    | _ => (0 : Int)) h.updater.fetch
  change (↑(images.caller.pc 31) : Int) = ↑images.updater.base at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongTarget

theorem wrongReturn : ¬Returned.Blocks (Returned.Test.replace images.validator 19 0xd65f0260) := by
  intro h
  have bad := congrArg (fun z => (capture z).map Prod.fst)
    (h.fine (Example.caller 77) ⟨Example.ram,[]⟩ 0)
  simp only [atWord,Pause.Point.run,mark] at bad
  change some 1024 = some (77 : Route.Word) at bad
  exact absurd bad (by decide +kernel)
#print axioms wrongReturn
#guard Returned.Test.small images
#guard Returned.Test.invalid images
#guard Returned.Test.large images
#guard Returned.Test.faults images
#guard Returned.Test.threshold images
#guard Returned.Test.readOrder images
{lifted()}
end Client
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
import Paths
#print axioms Mixed.stream
#print axioms Mixed.region
#print axioms Splice.prepend
#print axioms Network.visit
#print axioms Network.groups
#print axioms Network.complete
#print axioms Network.allWidths
#print axioms Network.call
#print axioms Network.preserved
#print axioms Paths.separated
#print axioms Paths.needed
#guard Paths.guards
#print axioms Direct.reply
#print axioms Direct.invoke
#print axioms PublicCall.check
#print axioms PublicCall.declined
#print axioms PublicCall.approved
#print axioms Returned.lap
#print axioms Returned.complete
#print axioms Returned.publicCall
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
#print axioms Route.Extension.run
#print axioms Framed.widen
#print axioms Framed.core
#print axioms Framed.carry
#print axioms Framed.fromCall
#print axioms Framed.region
#print axioms Framed.returns
#print axioms Framed.compare
#print axioms Framed.Example.witness
#print axioms Framed.Example.rejected
#print axioms Framed.Example.decoding
#print axioms Framed.Example.missingEvent
#print axioms Framed.Example.truncated
#print axioms Framed.Example.witness65
#print axioms Framed.Example.separate65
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
        src += proof(layout, info, previous["packet"]["add_counts"])
    audits, guards = src.count("#print axioms "), src.count("#guard ")
    if (audits, guards) != (165, 68):
        raise ValueError(f"unexpected check inventory: {audits} theorems, {guards} guards")
    with TemporaryDirectory() as path:
        out = Path(path)

        def lean(*args):
            try:
                return sp.check_output(
                    ["lean", "-j2", "-M1400", "-DwarningAsError=true", *args],
                    env=dict(os.environ, LEAN_PATH=path), cwd=HERE, text=True, stderr=sp.STDOUT)
            except sp.CalledProcessError as err:
                print(err.output[-2200:])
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

        compile_module("Paths")
        tmp = out / "Joins.lean"
        audit_probe(lean, tmp)
        tmp.write_text(src)
        audit(lean(tmp), audits)
        print("Two", "live" if binaries else "recorded", f"images, {audits} axiom audits, {guards} guards")


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit("usage: cross.py [directory-with-A-and-B]")
    check(Path(sys.argv[1]) if len(sys.argv) == 2 else None)
