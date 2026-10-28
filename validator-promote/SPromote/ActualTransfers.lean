import SPromote.Transfers
import SPromote.TargetLookup
import Validator.Lower.FragmentV1.LinearPaths

/-!
[inferred] Every inserted transfer instruction occupies its certified target
position. Straight-line PC semantics then give Located paths, ready for the
existing placement/safety theorem to derive actual instruction fetches.
-- @ref LLP 0002.003#118-s4-the-route — connect checked transfer words to actual located execution.
-/
namespace SPromote.ActualTransfers
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

structure Valid (index : Nat) : Prop where
  savePairs : (Transfers.saves index).map Copy.pair = Context.saves index
  reloadPairs : (Transfers.reloads index).map Copy.pair = Context.reloads index
  reloadSafe : ∀ operation ∈ Transfers.reloads index, operation.baseSafe
  unprotected : ∀ operation ∈ Transfers.saves index++Transfers.reloads index,
    OriginShape.allowed operation.pair.1 = false
  saveCode : (Transfers.saves index).zipIdx.all (fun (operation,offset) =>
    decide (Target.instructionAt (Target.point index+offset) = operation.instruction)) = true
  reloadCode : (Transfers.reloads index).zipIdx.all (fun (operation,offset) =>
    decide (Target.instructionAt (Target.returnLanding index+offset) = operation.instruction)) = true

theorem valid (index : Nat) : Valid index := by
  have checked := Transfers.any_site_checked index
  simp only [Transfers.siteCheck,Bool.and_eq_true,decide_eq_true_eq,and_assoc] at checked
  rcases checked with ⟨a,b,c,d,e,f⟩
  refine ⟨a,b,?_,?_,e,f⟩
  · intro operation member
    exact of_decide_eq_true (List.all_eq_true.mp c operation member)
  · intro operation member
    have notAllowed := List.all_eq_true.mp d operation member
    cases allowed : OriginShape.allowed operation.pair.1
    · rfl
    · simp only [allowed,Bool.not_true,Bool.false_eq_true] at notAllowed

theorem lookup_some (index : Nat) (bound : index < 8985) (instruction : Arm64.Instr)
    (equal : Target.instructionAt index = instruction) : promotedImage.intentions[index]? = some instruction := by
  rw [TargetLookup.instruction index bound] at equal
  have inside : index < promotedImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have value : promotedImage.intentions[index] = instruction := by
    simpa only [List.getElem?_eq_getElem inside,Option.getD_some] using equal
  simp only [List.getElem?_eq_getElem inside,value]

theorem copy_linear (operations : List (Copy words)) : Recipe.linear (operations.map Copy.instruction) = true := by
  induction operations with
  | nil => rfl
  | cons head tail ih =>
    rw [List.map_cons,Recipe.linear_cons,ih,Bool.and_true]
    cases head <;> rfl

theorem located (start : Nat) (operations : List (Copy 3238)) (state : FragmentV1Machine.State)
    (bound : start+operations.length ≤ 8985)
    (code : operations.zipIdx.all (fun (operation,offset) =>
      decide (Target.instructionAt (start+offset) = operation.instruction)) = true)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*start)) :
    Word.Located promotedImage (operations.map Copy.instruction) state := by
  apply Word.located_of_linear_slice promotedImage _ state start (copy_linear operations) _ pc
  intro index inside
  have opBound : index < operations.length := by simpa only [List.length_map] using inside
  have entry := List.all_eq_true.mp code ((operations.zipIdx)[index]'(by simpa using opBound))
    (List.getElem_mem (by simpa using opBound))
  have equal : Target.instructionAt (start+index) = (operations[index]).instruction := by
    simpa only [List.getElem_zipIdx,Nat.zero_add,decide_eq_true_eq] using entry
  have target := lookup_some (start+index) (by omega) _ equal
  simpa only [List.getElem?_map,List.getElem?_eq_getElem opBound,Option.map_some] using target

theorem saves_located (index : Nat) (bound : index < 8967) (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*Target.point index)) :
    Word.Located promotedImage ((Transfers.saves index).map Copy.instruction) state := by
  apply located (Target.point index) (Transfers.saves index) state _ (valid index).saveCode pc
  rw [Transfers.save_length]
  have limit := (Points.point_bounds index bound).1
  omega

#print axioms located
#print axioms saves_located
end SPromote.ActualTransfers
