import S4Homes.Recipe.HomeOperand

/-!
[observed] DataRel hides PC while operand safety ignores instruction fetch.
[inferred] These operand instructions have no PC-relative data input. This
syntax transport changes only PC; it preserves all data-access obligations.
-- @ref LLP 0002.003#118-s4-the-route — transport the closed home operand safety fact from DataRel's hidden PC.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1.Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

inductive Plain : Arm64.Instr → Prop
  | constant (op : Arm64.MoveWide) (dst : Fin 31) (imm : BitVec 16) (shift : Nat) :
      Plain (.moveWide .x64 op dst imm shift)
  | add (dst base rhs : Fin 31) : Plain (FragmentV1.Recipe.add dst base rhs)
  | move (dst src : Fin 31) : Plain (FragmentV1.Recipe.move dst src)
  | load (dst base : Fin 31) (off : Addr) : Plain (.memory true .x dst base (.offset off))

private theorem plain_exec (i : Arm64.Instr) (h : Plain i)
    (s : FragmentV1Machine.State) (pc : Addr) :
    Word.exec i (withPC s pc) = withPC (Word.exec i s) (pc+4) := by
  have modulus (r : Fin 31) : r.val % 32 = r.val := Nat.mod_eq_of_lt (by omega)
  cases h
  all_goals simp! [Word.exec, withPC, Arm64.exec, FragmentV1.Recipe.add, FragmentV1.Recipe.move,
    Arm64.execAdd, Arm64.execLogical, Arm64.execMoveWide, Arm64.execMemory,
    Arm64.writeback, Arm64.address, Arm64.State.write, Arm64.State.writeX,
    Arm64.State.read, Arm64.State.readX, Arm64.operand, reg_toNat,
    FragmentV1Machine.written, Arm64.Conformance.stores]
  all_goals simp_all [Arm64.execAdd, Arm64.execLogical, Arm64.execMoveWide, Arm64.execMemory,
    Arm64.writeback, Arm64.address, Arm64.State.write, Arm64.State.writeX,
    Arm64.State.read, Arm64.State.readX, Arm64.operand, modulus]
  all_goals split <;> simp_all

private theorem plain_access (i : Arm64.Instr) (h : Plain i)
    (s : FragmentV1Machine.State) (pc : Addr) :
    Lower.accesses i (withPC s pc).machine = Lower.accesses i s.machine := by
  cases h <;> rfl

theorem safe_withPC (code : List Arm64.Instr) (plain : ∀ i ∈ code, Plain i)
    (s : FragmentV1Machine.State) (pc : Addr) :
    Word.Safe code (withPC s pc) → Word.Safe code s := by
  induction code generalizing s pc with
  | nil => exact fun _ => trivial
  | cons i rest ih =>
    intro safe
    obtain ⟨head, tail⟩ := safe
    refine ⟨?_, ?_⟩
    · rw [plain_access i (plain i (by simp)) s pc] at head
      exact head
    · rw [plain_exec i (plain i (by simp)) s pc] at tail
      exact ih (fun j hj => plain j (by simp [hj])) (Word.exec i s) (pc+4) tail

private theorem constant_plain (dst : Fin 31) (value : Addr) :
    ∀ i ∈ compactConstant dst value, Plain i := by
  unfold compactConstant widePart
  split <;> split <;> split
  all_goals intro i hi
  all_goals simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at hi
  all_goals repeat' first | (rcases hi with hi | hi) | (subst i)
  all_goals exact .constant ..

private theorem load_plain (dst base : Fin 31) (off : Nat) :
    ∀ i ∈ compactMemoryAt true .x dst base off, Plain i := by
  unfold compactMemoryAt
  split
  · intro i hi; have same := List.mem_singleton.mp hi; subst i; exact .load ..
  · intro i hi
    rcases List.mem_append.mp hi with hi | hi
    · unfold compactAddress at hi
      rcases List.mem_append.mp hi with hi | hi
      · exact constant_plain _ _ i hi
      · have same := List.mem_singleton.mp hi; subst i; exact .add ..
    · have same := List.mem_singleton.mp hi; subst i; exact .load ..

theorem homeOperand_safe_withPC (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (pc : Addr) :
    Word.Safe (homeOperandCode layout home) (withPC s pc) →
      Word.Safe (homeOperandCode layout home) s := by
  apply safe_withPC
  unfold homeOperandCode
  split
  · intro i hi
    rcases List.mem_append.mp hi with hi | hi
    · exact load_plain _ _ _ i hi
    · exact load_plain _ _ _ i hi
  · cases home.register with
    | some r => intro i hi; have same := List.mem_singleton.mp hi; subst i; exact .move ..
    | none => exact load_plain _ _ _

#print axioms homeOperand_safe_withPC
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
