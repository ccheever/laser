import SShape.Split.Values.Classes
import SShape.Split.Values.ADRRows
import SShape.Split.Values.ControlValues

-- @ref LLP 0002.003#34-producers — compose the ordinary value adapter independently of shaped control, safety and memory rows.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

theorem relocated_pure (index : Nat) (instruction : Instr) (actual : Certificate.source index = instruction)
    (pure : SPromote.PureSound.supported instruction = true) : Checker.relocated index = instruction := by
  unfold Checker.relocated
  rw [actual]
  cases instruction <;> first | rfl | contradiction

theorem ordinary_control (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (after : List Nat) (carried : Carry index after)
    (instruction : Instr) (actual : Certificate.source index = instruction)
    (supported : SClean.RegisterControl.supported instruction = true) :
    DataAfter run (Word.exec instruction source) (Word.exec (Checker.relocated index) target) ∧
    LiveEq after (Word.exec instruction source).machine (Word.exec (Checker.relocated index) target).machine := by
  have definitions := fixed_defs index bound
  rw [actual] at definitions
  have defs : (demand index).defs = [] := by
    cases instruction <;> simp only [SClean.RegisterControl.supported] at supported <;> try contradiction <;> try exact of_decide_eq_true definitions
    case branch link off => cases link <;> first | exact of_decide_eq_true definitions | contradiction
    all_goals simpa only [fixedDefs,decide_eq_true_eq] using definitions
  have relocated : SClean.RegisterControl.supported (Checker.relocated index) = true := by
    unfold Checker.relocated
    rw [actual]
    cases instruction <;> simp only [SClean.RegisterControl.supported] at supported <;> try contradiction <;> try rfl
    case branch link off => cases link <;> first | rfl | contradiction
    all_goals simp only [SClean.RegisterControl.supported]
  exact control_data run index source target pair _ after equal
    (fun q member => carried q member (by rw [defs]; simp)) _ _ supported relocated

theorem regular_values (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (ordinary : special index = false)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (after : List Nat) (carried : Carry index after) (noLink : ∀ q ∈ after, q ≠ 30)
    (safe : ∀ event ∈ Lower.accesses (Certificate.source index) source.machine, AccessAllowed source event)
    (primitive : Monitor.Footprint run.a (Certificate.source index) source) :
    DataAfter run (Word.exec (Certificate.source index) source) (Word.exec (Checker.relocated index) target) ∧
    LiveEq after (Word.exec (Certificate.source index) source).machine (Word.exec (Checker.relocated index) target).machine := by
  by_cases pure : SPromote.PureSound.supported (Certificate.source index) = true
  · rw [relocated_pure index _ rfl pure]
    exact scalar_row run index source target pair bound equal after carried _ rfl pure
  by_cases control : SClean.RegisterControl.supported (Certificate.source index) = true
  · exact ordinary_control run index source target pair bound equal after carried _ rfl control
  have classed := class_checked index bound
  have pureFalse : SPromote.PureSound.supported (Certificate.source index) = false := Bool.eq_false_iff.mpr pure
  have controlFalse : SClean.RegisterControl.supported (Certificate.source index) = false := Bool.eq_false_iff.mpr control
  simp only [valueClass,pureFalse,controlFalse,Bool.false_or] at classed
  cases actual : Certificate.source index <;> simp only [actual] at classed <;> try contradiction
  case memory load size rt rn mode =>
    have relocated : Checker.relocated index = .memory load size rt rn mode := by unfold Checker.relocated; rw [actual]
    rw [relocated]
    rw [actual] at safe primitive
    exact memory_row run index source target pair bound equal after carried noLink load size rt rn mode actual safe primitive
  case branch link offset =>
    cases link with
    | false => contradiction
    | true =>
      have relocated : Checker.relocated index = .branch true (Certificate.displacement index offset) := by unfold Checker.relocated; rw [actual]
      rw [relocated]
      exact call_data run index source target pair bound ordinary equal after carried noLink offset actual
  case adr page rd offset =>
    cases page with
    | true => contradiction
    | false =>
      have relocated : Checker.relocated index = .adr false rd (Certificate.displacement index offset) := by unfold Checker.relocated; rw [actual]
      rw [relocated]
      exact adr_row run index source target pair bound equal after carried rd offset actual

#print axioms regular_values
end SShape.Split.Values
