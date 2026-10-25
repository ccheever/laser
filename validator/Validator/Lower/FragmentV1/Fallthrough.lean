import Validator.Lower.FragmentV1.BooleanExpressions

/-!
[inferred] Straight-line recipes advance one word per instruction. The
classification only concerns PC behavior and includes no safety premise.
-- @ref LLP 0002.003#34-producers — recipe lengths determine resolved branch displacements.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

def sequential : Arm64.Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => false
  | _ => true

def linear (code : List Arm64.Instr) : Bool := code.all sequential

theorem sequential_pc (i : Arm64.Instr) (s : Arm64.State) (h : sequential i = true) :
    (Arm64.exec i s).pc = s.pc+4 := by
  cases i <;> simp_all [sequential, Arm64.exec]

theorem advance_add (pc : Addr) (n m : Nat) :
    pc+BitVec.ofNat 64 (4*n)+BitVec.ofNat 64 (4*m) = pc+BitVec.ofNat 64 (4*(n+m)) := by
  simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

theorem linear_pc (code : List Arm64.Instr) (s : Arm64.State) (h : linear code = true) :
    (Lower.execList code s).pc = s.pc+BitVec.ofNat 64 (4*code.length) := by
  induction code generalizing s with
  | nil => simp
  | cons i rest ih =>
    have hh : sequential i = true ∧ linear rest = true := by
      simpa only [linear, List.all_cons, Bool.and_eq_true] using h
    obtain ⟨hi,hr⟩ := hh
    rw [Lower.execList_cons, ih _ hr, sequential_pc i s hi]
    simpa [Nat.add_comm] using advance_add s.pc 1 rest.length

@[simp] theorem linear_append (xs ys : List Arm64.Instr) :
    linear (xs++ys) = (linear xs && linear ys) := List.all_append

@[simp] theorem linear_nil : linear [] = true := rfl
@[simp] theorem linear_cons (i : Arm64.Instr) (rest : List Arm64.Instr) :
    linear (i::rest) = (sequential i && linear rest) := rfl

@[simp] theorem compactConstant_linear (dst : Fin 31) (v : Addr) :
    linear (compactConstant dst v) = true := by
  unfold compactConstant widePart
  split <;> split <;> split <;> rfl

@[simp] theorem normalizeCode_linear (width : Width) (dst : Fin 31) :
    linear (normalizeCode width dst) = true := by
  unfold normalizeCode
  split <;> rfl

@[simp] theorem signedCode_linear (width : Width) (sign : Signedness) (dst : Fin 31) :
    linear (signedCode width sign dst) = true := by
  unfold signedCode
  split <;> rfl

@[simp] theorem comparisonCode_linear (width : Width) (sign : Signedness) (op : CompareOp) :
    linear (comparisonCode width sign op) = true := by
  simp [comparisonCode, comparison, conditionCode, sequential]

@[simp] theorem boolNotCode_linear : linear boolNotCode = true := by
  simp [boolNotCode, logical, sequential]

end Recipe
namespace Expression
open Recipe

theorem Tree.linear (tree : Tree width) (slots : Nat → Nat) (depth : Nat) :
    Recipe.linear (tree.code slots depth) = true := by
  induction tree generalizing depth with
  | literal v => exact compactConstant_linear 0 _
  | «local» name r v h0 h1 => rfl
  | neg arg ih => simp [Tree.code, ih, negate, sequential]
  | not arg ih => simp [Tree.code, ih, complement, sequential]
  | binary op lhs rhs il ir =>
    cases op <;> simp [Tree.code, il, ir, save, restore, move,
      Op.instruction, Recipe.add, Recipe.sub, mul, logical, sequential]

theorem pairCode_linear (lhs : Tree leftWidth) (rhs : Tree rightWidth) (slots : Nat → Nat) (depth : Nat) :
    Recipe.linear (pairCode slots depth lhs rhs) = true := by
  simp [pairCode, Tree.linear, save, restore, move, sequential]

theorem Tree.pc (tree : Tree width) (slots : Nat → Nat) (depth : Nat) (s : Arm64.State) :
    (Lower.execList (tree.code slots depth) s).pc =
      s.pc+BitVec.ofNat 64 (4*(tree.code slots depth).length) :=
  linear_pc _ s (tree.linear slots depth)

#print axioms sequential_pc
#print axioms linear_pc
#print axioms Tree.pc
end Expression
end Validator.Lower.FragmentV1
