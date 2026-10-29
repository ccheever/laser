import STune.Split.Control.RowFrame
import STune.Split.Control.ScalarOps
import STune.Split.Control.FlowChecks

/-!
[inferred] Ordinary recipe rows interpret their actual scalar effects on
each side; only the separately checked LR frame is shared.
-- @ref LLP 0002.003#34-producers — lift paired scalar normalization into the control invariant.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

def optionalScalar (instruction : Option Instr) (values : Nat → Term) : Option (Nat → Term) :=
  match instruction with | none => some values | some instruction => Symbolic.scalar instruction values

theorem data_scalar (instruction : Instr) (form : dataScalar instruction = true) :
    ∃ summary : SPromote.Static.Effects, SPromote.Static.effects instruction = some summary ∧
      (∀ q ∈ summary.uses, dataLocation q) ∧ 30 ∉ summary.definitions := by
  unfold dataScalar at form
  cases computed : SPromote.Static.effects instruction with
  | none => simp only [computed,Bool.false_eq_true] at form
  | some summary =>
    simp only [computed,Bool.and_eq_true] at form
    refine ⟨summary,rfl,?_,?_⟩
    · intro q member
      exact of_decide_eq_true (List.all_eq_true.mp form.1 q member)
    · intro present
      have yes := List.contains_iff_mem.mpr present
      rw [yes] at form
      exact Bool.noConfusion form.2

theorem row_scalar (run : Run) (index : Nat) (bound : index < 6027)
    (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (values after : Symbolic.Pair) (environment : Variable → Addr)
    (leftData : DataHolds values.source environment source.machine)
    (rightData : DataHolds values.target environment target.machine)
    (sourceForm : dataScalar (Certificate.source index) = true)
    (targetForm : (selected index).toList.all dataScalar = true)
    (checked : ((Symbolic.scalar (Certificate.source index) values.source).bind fun left =>
      (optionalScalar (selected index) values.target).bind fun right => some (Symbolic.Pair.mk left right)) = some after) :
    CoreResult run index source target environment after := by
  cases sourceChecked : Symbolic.scalar (Certificate.source index) values.source with
  | none => simp only [sourceChecked,Option.bind] at checked; contradiction
  | some left =>
    cases targetChecked : optionalScalar (selected index) values.target with
    | none => simp only [sourceChecked,targetChecked,Option.bind] at checked; contradiction
    | some right =>
      simp only [sourceChecked,targetChecked,Option.bind,Option.some.injEq] at checked
      cases checked
      obtain ⟨sourceEffect,sourceEffects,sourceInputs,sourceAbsent⟩ := data_scalar _ sourceForm
      have sourceSupported := scalar_supported _ _ _ sourceChecked
      have sourceLink := scalar_link _ sourceEffect sourceSupported sourceEffects sourceAbsent source.machine
      have rightFacts : DataHolds right environment (optional (selected index) target).machine ∧
          (optional (selected index) target).machine.x 30 = target.machine.x 30 ∧
          (∀ instruction, selected index = some instruction → Arm64.Conformance.stores instruction target.machine = []) := by
        cases chosen : selected index with
        | none =>
          simp only [optionalScalar,chosen,Option.some.injEq] at targetChecked
          cases targetChecked
          exact ⟨rightData,rfl,by intros instruction absent; cases absent⟩
        | some instruction =>
          have form := List.all_eq_true.mp targetForm instruction (by rw [chosen]; exact List.mem_singleton_self _)
          obtain ⟨effect,effects,inputs,absent⟩ := data_scalar instruction form
          have compiled : Symbolic.scalar instruction values.target = some right := by simpa only [optionalScalar,chosen] using targetChecked
          have supported := scalar_supported instruction _ _ compiled
          refine ⟨scalar_data instruction values.target right environment target.machine rightData effect effects inputs compiled,
            scalar_link instruction effect supported effects absent target.machine,?_⟩
          intro candidate same
          have equal := Option.some.inj same
          cases equal
          exact scalar_no_stores instruction supported target.machine
      refine ⟨no_stores_heap run index bound source target heap
        (scalar_no_stores _ sourceSupported source.machine) rightFacts.2.2 ?_,
        scalar_data _ values.source left environment source.machine leftData sourceEffect sourceEffects sourceInputs sourceChecked,
        rightFacts.1⟩
      change ReturnOrigin run ((Arm64.exec _ source.machine).x 30) _
      rw [sourceLink,rightFacts.2.1]
      exact heap.link

end STune.Split.Control
