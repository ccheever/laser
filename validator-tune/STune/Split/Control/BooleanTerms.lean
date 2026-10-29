import STune.Split.Control.Predicates

/-!
[inferred] Only literal CSET and XOR Boolean constructors justify the
nonzero-to-NZCV conversion.
-- @ref LLP 0002.003#34-producers — interpret Boolean predicates in the fixed ISA.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

def booleanCheck : Term → Bool
  | .apply (.select .x64 .csinc condition) (.literal 0) (.literal 0) (.literal 0) flags =>
    decide (condition.toNat < 14)
  | .apply (.logic .x64 .eor false false) inner (.literal 1) (.literal 0) (.literal 0) => booleanCheck inner
  | _ => false

theorem boolean_check_sound (value : Term) (checked : booleanCheck value = true) : BooleanTerm value := by
  fun_induction booleanCheck value with
  | case1 condition flags => exact .cset condition flags (of_decide_eq_true checked)
  | case2 inner ih => exact .invert inner (ih checked)
  | case3 => contradiction

def bitCheck (value : Term) : Bool := match value with
  | .literal bits => decide (bits = 0 ∨ bits = 1)
  | _ => booleanCheck value

theorem boolean_found (value : Term) (known : BooleanTerm value) :
    ∃ condition flags inverted, Symbolic.boolean value = some (condition,flags,inverted) := by
  induction known with
  | cset condition flags bound => exact ⟨condition,flags,false,rfl⟩
  | invert inner known ih =>
    obtain ⟨condition,flags,inverted,found⟩ := ih
    exact ⟨condition,flags,!inverted,by change (Symbolic.boolean inner).bind _ = _; rw [found]; rfl⟩

theorem bit_check_sound (value : Term) (checked : bitCheck value = true) (environment : Variable → Addr) :
    value.eval environment = 0 ∨ value.eval environment = 1 := by
  cases value with
  | literal bits => exact of_decide_eq_true checked
  | input symbol => cases checked
  | apply op a b c d =>
    have boolean := boolean_check_sound _ checked
    obtain ⟨condition,flags,inverted,found⟩ := boolean_found _ boolean
    have equal := (boolean_value _ boolean condition flags inverted found environment).2
    rw [equal]
    split <;> simp

def branchBoolean (instruction : Instr) (values : Nat → Term) : Bool :=
  match instruction with
  | .compareBranch _ _ register _ =>
    if (Symbolic.boolean (read values register)).isSome then booleanCheck (read values register) else true
  | _ => true


end STune.Split.Control
