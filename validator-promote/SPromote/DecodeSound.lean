import SPromote.Target
import Validator.Lower.FragmentV1Alloc.DecodeProof

/-!
[inferred] Bounded decoder checks compose into the existing full-prefix
placement predicate. No native computation or allocator implementation supplies
a proof, and pool words remain part of the placed artifact's full extent.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect chunk decoder certificates to actual complete image placement.
-/
namespace SPromote.DecodeSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem prefix_of_index (words : List (BitVec 32)) (instructions : List Arm64.Instr)
    (bound : instructions.length ≤ words.length)
    (decoded : ∀ index (inside : index < instructions.length),
      Arm64.decode (words[index]!) = some instructions[index]) : decodePrefix words instructions := by
  induction instructions generalizing words with
  | nil => simp [decodePrefix]
  | cons instruction instructions ih =>
    cases words with
    | nil => simp at bound
    | cons word words =>
      refine ⟨?_,ih words (by simpa using Nat.le_of_succ_le_succ bound) ?_⟩
      · have headEq : (instruction::instructions)[0] = instruction := by rfl
        have first := decoded 0 (by simp)
        change Arm64.decode word = some ((instruction::instructions)[0]) at first
        exact first.trans (congrArg some headEq)
      · intro index inside
        have successorInside : index+1 < (instruction::instructions).length := by
          simpa only [List.length_cons] using Nat.succ_lt_succ inside
        have indexEq : (instruction::instructions)[index+1] = instructions[index] := by rfl
        have next := decoded (index+1) (by simpa using Nat.succ_lt_succ inside)
        change Arm64.decode words[index]! = some ((instruction::instructions)[index+1]) at next
        exact next.trans (congrArg some indexEq)

theorem array_block (words : Array (BitVec 32)) (instructions : Array Arm64.Instr)
    (bound : instructions.size ≤ words.size)
    (checked : instructions.zipIdx.all (fun pair =>
      match words[pair.2]? with
      | some word => decide (Arm64.decode word = some pair.1)
      | none => false) = true) : decodePrefix words.toList instructions.toList := by
  apply prefix_of_index words.toList instructions.toList (by simpa using bound)
  intro index inside
  have hi : index < instructions.size := by simpa using inside
  have hw : index < words.size := Nat.lt_of_lt_of_le hi bound
  have entry := Array.all_eq_true.mp checked index (by simpa using hi)
  have extracted : Arm64.decode words[index] = some instructions[index] := by
    simpa only [Array.getElem_zipIdx,Array.getElem?_eq_getElem hw,
      Nat.zero_add,decide_eq_true_eq] using entry
  simpa only [getElem!_pos words.toList index (by simpa using hw),Array.getElem_toList] using extracted

theorem prefix_pair (leftWords rightWords : List (BitVec 32))
    (leftCode rightCode : List Arm64.Instr)
    (same : leftWords.length = leftCode.length)
    (left : decodePrefix leftWords leftCode) (right : decodePrefix rightWords rightCode) :
    decodePrefix (leftWords++rightWords) (leftCode++rightCode) := by
  induction leftCode generalizing leftWords with
  | nil => cases leftWords <;> simp_all [decodePrefix]
  | cons instruction tail ih =>
    cases leftWords with
    | nil => simp at same
    | cons word words =>
      exact ⟨left.1,ih words (Nat.succ.inj same) left.2⟩

def tail (chunks : Array (Array α)) (index : Nat) : List α :=
  (chunks.toList.drop index).flatMap Array.toList

theorem tail_cons (chunks : Array (Array α)) (index : Nat) (inside : index < chunks.size) :
    tail chunks index = (chunks[index]).toList ++ tail chunks (index+1) := by
  unfold tail
  rw [List.drop_eq_getElem_cons (by simpa using inside)]
  simp

theorem join (words : Array (Array (BitVec 32))) (code : Array (Array Arm64.Instr))
    (index : Nat) (wordBound : index < words.size) (codeBound : index < code.size)
    (same : (words[index]).size = (code[index]).size)
    (head : decodePrefix (words[index]).toList (code[index]).toList)
    (rest : decodePrefix (tail words (index+1)) (tail code (index+1))) :
    decodePrefix (tail words index) (tail code index) := by
  rw [tail_cons words index wordBound,tail_cons code index codeBound]
  exact prefix_pair _ _ _ _ (by simpa using same) head rest

#print axioms array_block
#print axioms join
end SPromote.DecodeSound
