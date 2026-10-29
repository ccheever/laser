import STune.Split.Control.PredicatesData
import STune.Split.Control.BooleanTerms

/-!
[inferred] A branch needs a Boolean interpretation only for its own tested
operand. Other dead Boolean-shaped terms impose no machine premise.
-- @ref LLP 0002.003#34-producers — retain exactly the Boolean side condition checked by replay.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

def BooleanOperands (instruction : Instr) (values : Nat → Term) : Prop :=
  match instruction with
  | .compareBranch _ _ register _ => (Symbolic.boolean (read values register)).isSome = true → BooleanTerm (read values register)
  | _ => True

theorem guard_sound_local (instruction : Instr) (values : Nat → Term)
    (environment : Variable → Addr) (state : Arm64.State)
    (holds : Holds values environment state)
    (booleans : BooleanOperands instruction values) (guard : Symbolic.Guard)
    (found : Symbolic.guard instruction values = some guard) :
    predicate instruction state = some (guardValue environment guard) := by
  cases instruction <;> simp only [Symbolic.guard] at found
  case branchCond condition off =>
    cases found
    rw [predicate,flag_guard_value,holds 32 (by simp)]
    simp [view,flags_roundtrip]
  case compareBranch width nonzero register off =>
    generalize termEq : read values register = term at found
    cases term with
    | literal bits =>
      cases found
      have actual := read_eval values environment state holds register false
      rw [termEq] at actual
      simpa only [predicate,guardValue,Term.eval,Arm64.State.read,←actual] using rfl
    | input v =>
      change some (.compare width nonzero (.input v)) = some guard at found
      cases found
      simp only [predicate,guardValue,←read_eval values environment state holds register false,termEq,Arm64.State.read]
    | apply op a b c d =>
      cases boolFound : Symbolic.boolean (.apply op a b c d) with
      | none =>
        simp only [boolFound] at found
        cases found
        simp only [predicate,guardValue,←read_eval values environment state holds register false,termEq,Arm64.State.read]
      | some triple =>
        obtain ⟨condition,flags,inverted⟩ := triple
        simp only [boolFound] at found
        cases found
        have boolean := booleans (by rw [termEq,boolFound]; rfl)
        rw [termEq] at boolean
        have equal := boolean_compare _ boolean condition flags inverted boolFound environment width nonzero
        simpa only [predicate,Arm64.State.read,←read_eval values environment state holds register false,termEq] using congrArg some equal
  case testBranch nonzero register bit off =>
    cases found
    simp only [predicate,guardValue,read_eval values environment state holds register false]
  all_goals contradiction

theorem branch_boolean_sound (instruction : Instr) (values : Nat → Term)
    (checked : branchBoolean instruction values = true) : BooleanOperands instruction values := by
  cases instruction <;> first | trivial | skip
  rename_i width nonzero register off
  intro recognized
  have accepted : booleanCheck (read values register) = true := by
    simpa only [branchBoolean,recognized,↓reduceIte] using checked
  exact boolean_check_sound _ accepted

theorem guard_sound_data_local (instruction : Instr) (values : Nat → Term) (environment : Variable → Addr)
    (state : Arm64.State) (holds : DataHolds values environment state) (ordinary : predicateData instruction)
    (booleans : BooleanOperands instruction values)
    (guard : Symbolic.Guard) (found : Symbolic.guard instruction values = some guard) :
    predicate instruction state = some (guardValue environment guard) := by
  rw [←data_state_predicate instruction values environment state ordinary]
  exact guard_sound_local instruction values environment _ (data_state_holds values environment state holds) booleans guard found

end STune.Split.Control
