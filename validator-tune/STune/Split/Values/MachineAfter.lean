import STune.Split.Values.Fields
import STune.Split.Values.SiteFacts
import SClean.ReservedRows

/-!
[inferred] Entry snapshots and the frame-base register are preserved by the
actual literal instructions, independently of the symbolic value reasoning.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — assemble actual machine fields on a mapped successor.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point

theorem source_reserved (index : Nat) (bound : index < 6027) : ReservedInstruction (Certificate.source index) := by
  have equal : Certificate.source index = SClean.Position.target index :=
    (Lookup.source index bound).trans (SClean.TargetLookup.instruction index bound).symm
  rw [equal]
  exact SClean.ReservedRows.target index bound

theorem target_reserved (index : Nat) (bound : index < 4419) : ReservedInstruction (Certificate.target index) := by
  have within : index < tunedImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have actual := Lookup.instruction index bound
  rw [List.getElem?_eq_getElem within,Option.getD_some] at actual
  rw [actual]
  exact tuned_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.getElem_mem within)

theorem machine_after (run : STune.Run) (index nextIndex : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (instruction : Instr) (next : Option Instr)
    (bound : index < 6027) (actual : Certificate.source index = instruction) (selection : next = Certificate.selected index)
    (fields : DataAfter run (Word.exec instruction source) (optional next target))
    (sourcePC : (Word.exec instruction source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*nextIndex))
    (targetPC : (optional next target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point nextIndex)) :
    MachinePair run nextIndex (Word.exec instruction source) (optional next target) := by
  have left := source_reserved index bound
  rw [actual] at left
  have rightBase : (optional next target).machine.x 6 = target.machine.x 6 := by
    cases next with
    | none => rfl
    | some candidate =>
      have kept := selected_some index candidate selection
      have equal : candidate = Certificate.target (Certificate.point index) := by
        unfold Certificate.selected at selection
        rw [kept] at selection
        exact Option.some.inj selection
      rw [equal]
      exact (target_reserved _ (Sound.target_bound index bound kept) target.machine).2.1
  exact ⟨pair.sourceEntry,by cases next <;> exact pair.targetEntry,sourcePC,targetPC,
    (left source.machine).2.1.trans pair.sourceBase,rightBase.trans pair.targetBase,fields.memory,fields.link,fields.words⟩

#print axioms machine_after
end STune.Split.Values
