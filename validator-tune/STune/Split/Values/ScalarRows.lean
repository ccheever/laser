import STune.Split.Values.Fields

/-!
[inferred] Pure scalar rows change interpreted data but preserve memory and
saved-link origins. Only declared effects are used for the LR frame proof.
-- @ref LLP 0002.003#34-producers — close ordinary scalar steps with routed operands.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def optionalScalar (next : Option Instr) (values : Nat → Term) : Option (Nat → Term) :=
  match next with | none => some values | some instruction => Symbolic.scalar instruction values

theorem scalar_compiled (instruction : Instr) (values next : Nat → Term)
    (checked : Symbolic.scalar instruction values = some next) :
    ∃ action, SClean.Scalar.compile instruction values = some action := by
  unfold Symbolic.scalar at checked
  cases compiled : SClean.Scalar.compile instruction values with
  | none => simp only [compiled,Bind.bind,Option.bind] at checked; contradiction
  | some action => exact ⟨action,rfl⟩

theorem scalar_frame (instruction : Instr) (values next : Nat → Term) (state : FragmentV1Machine.State)
    (form : scalarForm instruction = true) (checked : Symbolic.scalar instruction values = some next) :
    (∀ address, (Word.exec instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec instruction state).initialized address = state.initialized address) ∧
      (Word.exec instruction state).machine.x 30 = state.machine.x 30 := by
  obtain ⟨action,compiled⟩ := scalar_compiled instruction values next checked
  have eligible := SClean.Split.Memory.Cleanup.scalar_supported instruction values action compiled
  have noWrites := SClean.Split.Memory.Cleanup.scalar_no_stores instruction values action compiled
  refine ⟨no_store_frame instruction state (SClean.SafetyShape.no_stores instruction noWrites state.machine),?_⟩
  unfold scalarForm at form
  cases effects : SPromote.Static.effects instruction with
  | none => simp only [effects] at form; contradiction
  | some summary =>
    simp only [effects,Bool.and_eq_true] at form
    have absent : (30 : Fin 31).val ∉ summary.definitions := by
      intro member
      have excluded := of_decide_eq_true (List.all_eq_true.mp form.2 30 member)
      exact excluded.2.1 rfl
    have noWriteback : SPromote.SummarySound.NoWriteback instruction := by
      cases instruction <;> simp_all only [SPromote.PureSound.supported,SPromote.SummarySound.NoWriteback,Bool.false_eq_true]
    exact SPromote.SummarySound.register_frame instruction summary effects noWriteback state.machine 30 absent

theorem scalar_row (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (instruction : Instr) (next : Option Instr) (leftValues rightValues : Nat → Term)
    (sourceForm : scalarForm instruction = true) (targetForm : ∀ candidate ∈ next.toList, scalarForm candidate = true)
    (leftRun : Symbolic.scalar instruction values.source = some leftValues)
    (rightRun : optionalScalar next values.target = some rightValues) :
    Meaning run.a.imageBase ⟨leftValues,rightValues⟩ (Word.exec instruction source).machine (optional next target).machine ∧
      DataAfter run (Word.exec instruction source) (optional next target) := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  have first := scalar_frame instruction values.source leftValues source sourceForm leftRun
  cases next with
  | none =>
    have equal : values.target = rightValues := Option.some.inj rightRun
    subst rightValues
    refine ⟨⟨environment,based,adrs,scalar_holds instruction values.source leftValues environment source.machine left sourceForm leftRun,right⟩,?_⟩
    apply frame_fields run index source target _ target pair first.1 (fun _ => ⟨rfl,rfl⟩)
    rw [first.2]
    exact pair.link
  | some candidate =>
    have form := targetForm candidate (by simp)
    have second := scalar_frame candidate values.target rightValues target form rightRun
    refine ⟨⟨environment,based,adrs,scalar_holds instruction values.source leftValues environment source.machine left sourceForm leftRun,
      scalar_holds candidate values.target rightValues environment target.machine right form rightRun⟩,?_⟩
    apply frame_fields run index source target _ _ pair first.1 second.1
    rw [first.2,second.2]
    exact pair.link

#print axioms scalar_row
end STune.Split.Values
