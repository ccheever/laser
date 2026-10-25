import Validator.Lower.FragmentV1.ScalarExtras
import Validator.Lower.FragmentV1.Structured

/-!
[inferred] B2's Boolean XOR and CBZ/CBNZ short-circuit seams. The right operand
is not evaluated on the short branch in either the IR rule or the word rule.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve short-circuit evaluation.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

def boolNotCode : List Arm64.Instr := compactConstant 1 1 ++ [logical .eor 0 0 1]

theorem boolNotCode_value (s : Arm64.State) (b : Bool) (h : s.x 0 = valueBits (.bool b)) :
    (Lower.execList boolNotCode s).x 0 = valueBits (.bool (!b)) := by
  simp [boolNotCode, Recipe.logical_correct, show Arm64.Logic.eor ≠ .ands by decide,
    compactConstant_value, compactConstant_other, h]
  cases b <;> decide

def boolBranch (shortTrue : Bool) (offset : Addr) : Arm64.Instr :=
  .compareBranch .x64 shortTrue (reg 0) offset

theorem boolBranch_pc (s : Arm64.State) (shortTrue b : Bool) (offset : Addr)
    (h : s.x 0 = valueBits (.bool b)) :
    (Arm64.exec (boolBranch shortTrue offset) s).pc =
      if b == shortTrue then s.pc+offset else s.pc+4 := by
  have he : Arm64.exec (boolBranch shortTrue offset) s =
      {s with pc := if (s.x 0 != 0) == shortTrue then s.pc+offset else s.pc+4} := by
    simp [boolBranch, Arm64.exec, Arm64.State.read, Arm64.Width.bits]
  rw [he]
  cases b <;> cases shortTrue <;> simp [h, valueBits]

theorem boolBranch_value (s : Arm64.State) (shortTrue : Bool) (offset : Addr) :
    (Arm64.exec (boolBranch shortTrue offset) s).x 0 = s.x 0 := rfl

theorem boolBranch_safe (s : FragmentV1Machine.State) (shortTrue : Bool) (offset : Addr) :
    Word.Safe [boolBranch shortTrue offset] s := by
  simp [Word.Safe, boolBranch, Lower.accesses]

/-- This path omits the RHS entirely and retains the LHS's canonical Bool. -/
theorem shortBranch_value (s : Arm64.State) (shortTrue : Bool) (offset : Addr)
    (h : s.x 0 = valueBits (.bool shortTrue)) :
    (Lower.execList [boolBranch shortTrue offset] s).x 0 = valueBits (.bool shortTrue) ∧
      (Lower.execList [boolBranch shortTrue offset] s).pc = s.pc+offset := by
  refine ⟨h, ?_⟩
  simpa [show (shortTrue == shortTrue) = true by cases shortTrue <;> rfl]
    using boolBranch_pc s shortTrue shortTrue offset h

/-- On the other branch, the right operand supplies the resulting Bool. -/
theorem evaluateRight_value (s : Arm64.State) (shortTrue rhsValue : Bool) (offset : Addr)
    (right : List Arm64.Instr)
    (hr : (Lower.execList right (Arm64.exec (boolBranch shortTrue offset) s)).x 0 =
      valueBits (.bool rhsValue)) :
    (Lower.execList ([boolBranch shortTrue offset] ++ right) s).x 0 = valueBits (.bool rhsValue) := hr

end Recipe
namespace Expression

theorem andThen_false (frame : Frame) (ir : Showcase.FragmentV1.State) (left right : Expr)
    (h : Showcase.FragmentV1.eval frame ir left = .ok (.bool false)) :
    Showcase.FragmentV1.eval frame ir (.andThen left right) = .ok (.bool false) := by
  rw [Showcase.FragmentV1.eval, h]
  rfl

theorem andThen_true (frame : Frame) (ir : Showcase.FragmentV1.State) (left right : Expr) (b : Bool)
    (h : Showcase.FragmentV1.eval frame ir left = .ok (.bool true))
    (g : Showcase.FragmentV1.eval frame ir right = .ok (.bool b)) :
    Showcase.FragmentV1.eval frame ir (.andThen left right) = .ok (.bool b) := by
  rw [Showcase.FragmentV1.eval, h]
  simp only [bind, Except.bind, Value.asBool, pure, Except.pure]
  rw [g]
  rfl

theorem orElse_true (frame : Frame) (ir : Showcase.FragmentV1.State) (left right : Expr)
    (h : Showcase.FragmentV1.eval frame ir left = .ok (.bool true)) :
    Showcase.FragmentV1.eval frame ir (.orElse left right) = .ok (.bool true) := by
  rw [Showcase.FragmentV1.eval, h]
  rfl

theorem orElse_false (frame : Frame) (ir : Showcase.FragmentV1.State) (left right : Expr) (b : Bool)
    (h : Showcase.FragmentV1.eval frame ir left = .ok (.bool false))
    (g : Showcase.FragmentV1.eval frame ir right = .ok (.bool b)) :
    Showcase.FragmentV1.eval frame ir (.orElse left right) = .ok (.bool b) := by
  rw [Showcase.FragmentV1.eval, h]
  simp only [bind, Except.bind, Value.asBool, pure, Except.pure]
  rw [g]
  rfl

#print axioms Recipe.boolNotCode_value
#print axioms Recipe.boolBranch_pc
#print axioms andThen_false
#print axioms orElse_false
end Expression
end Validator.Lower.FragmentV1
