import S4Homes.R3.Contracts

/-!
[observed] S3's generic EncodingProof lemmas with its concrete LexerData import
removed. No snapshot or whole-image evaluation is needed for a generic row.
-- @ref LLP 0002.003#34-producers — recover generic encoding without concrete lexer data.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc

def encodeInstructions : List Arm64.Instr → LowerM (List (BitVec 32))
  | [] => .ok []
  | instruction :: rest => do
    let word ← Encode.checkedEncode instruction
    return word :: (← encodeInstructions rest)

theorem encodeInstructions_append (head tail : List Arm64.Instr) :
    encodeInstructions (head ++ tail) = (do
      let a ← encodeInstructions head
      let b ← encodeInstructions tail
      return a ++ b) := by
  induction head with
  | nil => cases h : encodeInstructions tail <;> simp [encodeInstructions, h, bind, pure, Except.bind, Except.pure]
  | cons instruction head ih =>
    cases hc : Encode.checkedEncode instruction <;>
      cases hh : encodeInstructions head <;> cases ht : encodeInstructions tail <;>
      simp [encodeInstructions, hc, hh, ht, ih, bind, pure, Except.bind, Except.pure]

theorem encodeInstructions_append_ok {head : List Arm64.Instr} {words : List (BitVec 32)}
    (h : encodeInstructions head = .ok words) (tail : List Arm64.Instr) :
    encodeInstructions (head ++ tail) = (do
      let rest ← encodeInstructions tail
      return words ++ rest) := by
  rewrite [encodeInstructions_append, h]
  rfl

theorem secondPass_instructions (code all : Encode.LabelMap) (instructions : List Arm64.Instr) (pc : Nat) :
    Encode.secondPass code all (instructions.map Encode.Item.instruction) pc = (do
      let words ← encodeInstructions instructions
      return (instructions, words)) := by
  induction instructions generalizing pc with
  | nil => rfl
  | cons instruction instructions ih =>
    simp only [List.map_cons, Encode.secondPass, Encode.resolve, bind, pure, Except.bind, Except.pure]
    rewrite [ih]
    cases hc : Encode.checkedEncode instruction <;> cases ht : encodeInstructions instructions <;>
      simp [encodeInstructions, hc, ht, bind, pure, Except.bind, Except.pure]

theorem firstPass_entry (entry : String) (instructions : List Arm64.Instr) :
    Encode.firstPass (.label entry :: instructions.map Encode.Item.instruction) 0 [] =
      Encode.firstPass (instructions.map Encode.Item.instruction) 0 [(entry, 0)] := rfl

theorem firstPass_instructions (instructions : List Arm64.Instr) (pc : Nat) (labels : Encode.LabelMap)
    (bound : pc + 4*instructions.length ≤ 2^32) :
    Encode.firstPass (instructions.map Encode.Item.instruction) pc labels =
      .ok (labels, pc + 4*instructions.length) := by
  induction instructions generalizing pc with
  | nil => simp [Encode.firstPass]
  | cons instruction instructions ih =>
    have step : pc+4 ≤ 2^32 := by simp only [List.length_cons] at bound; omega
    have tail : pc+4 + 4*instructions.length ≤ 2^32 := by simp only [List.length_cons] at bound; omega
    rewrite [List.map_cons, Encode.firstPass, if_pos step]
    simpa [Nat.add_assoc, Nat.add_comm, Nat.add_left_comm, Nat.mul_add] using ih (pc+4) tail
    all_goals intro name h; cases h

theorem secondPass_entry (code all : Encode.LabelMap) (entry : String)
    (instructions : List Arm64.Instr) (pc : Nat) :
    Encode.secondPass code all (.label entry :: instructions.map Encode.Item.instruction) pc =
      Encode.secondPass code all (instructions.map Encode.Item.instruction) pc := rfl

#print axioms secondPass_instructions
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
