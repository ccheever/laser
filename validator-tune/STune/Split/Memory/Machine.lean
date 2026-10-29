import STune.Split.Memory.MemoryStep
import STune.Split.Memory.SourceFacts
import STune.Lookup
import SClean.ReservedRows

/-!
[inferred] The local joint invariant tracks actual mapped PCs, unchanged
frame/SP values, retained bytes and initialized ghosts, and return origins.
Only its retained-byte projection is needed by the requested row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep the independent memory induction tied to actual execution.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def nextState (next : Option Instr) (state : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match next with | none => state | some word => Word.exec word state

def nextMachine (next : Option Instr) (state : Arm64.State) : Arm64.State :=
  match next with | none => state | some word => Arm64.exec word state

structure Machine (run : Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop where
  sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point index)
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  bytes : Bytes.Related run.a source target
  links : Links.Related run source target

namespace Machine

theorem initial (run : Run) : Machine run 0 (Reference.state run.a run.target) run.target := by
  have frame : run.target.machine.x 6 = run.a.frames := run.machine.2.2.2.2.2.2.2.2
  have pc := run.entry.pc
  change run.target.machine.pc = run.a.imageBase+BitVec.ofNat 64 0 at pc
  refine ⟨pc,?_,frame,frame,rfl,Bytes.initial run,Links.initial run⟩
  rw [Sound.root]
  exact pc

theorem source_reserved (index : Nat) (bound : index < 6027) : ReservedInstruction (Certificate.source index) :=
  SClean.ReservedRows.target index bound

theorem target_reserved (index : Nat) (bound : index < 4419) : ReservedInstruction (Certificate.target index) := by
  have inside : index < tunedImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have actual := Lookup.instruction index bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at actual
  rw [actual]
  exact tuned_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.getElem_mem inside)

theorem selected_reserved (index : Nat) (bound : index < 6027) (word : Instr)
    (selected : Certificate.selected index = some word) : ReservedInstruction word := by
  unfold Certificate.selected at selected
  cases kept : Certificate.kept index with
  | false => simp only [kept,Bool.false_eq_true,↓reduceIte] at selected; contradiction
  | true =>
    simp only [kept,↓reduceIte,Option.some.injEq] at selected
    rw [←selected]
    exact target_reserved _ (Sound.target_bound index bound kept)

theorem reserved {run : Run} {index : Nat} {source target : FragmentV1Machine.State}
    (pair : Machine run index source target) (bound : index < 6027) :
    (Word.exec (Certificate.source index) source).machine.x 6 = run.a.frames ∧
    (nextState (Certificate.selected index) target).machine.x 6 = run.a.frames ∧
    (Word.exec (Certificate.source index) source).machine.sp = (nextState (Certificate.selected index) target).machine.sp := by
  have left := source_reserved index bound source.machine
  have right : (nextState (Certificate.selected index) target).machine.sp = target.machine.sp ∧
      (nextState (Certificate.selected index) target).machine.x 6 = target.machine.x 6 := by
    cases selected : Certificate.selected index with
    | none => exact ⟨rfl,rfl⟩
    | some word => exact ⟨(selected_reserved index bound word selected target.machine).1,
        (selected_reserved index bound word selected target.machine).2.1⟩
  exact ⟨left.2.1.trans pair.sourceBase,right.2.trans pair.targetBase,left.1.trans (pair.stack.trans right.1.symm)⟩

end Machine
#print axioms Machine.initial
#print axioms Machine.reserved
end STune.Split.Memory
