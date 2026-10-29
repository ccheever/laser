import SClean.ActionDemand

/-!
[inferred] Interpret pure instructions with live values only. Dead inputs are
completed with literal actual values, then discarded by the checked dependency
and carry conditions. This avoids requiring equality of dead load results.
-- @ref LLP 0002.003#34-producers — lift the scalar checker under liveness rather than all physical registers.
-/
namespace SClean.PureDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions CompileDependencies ActionDemand
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

noncomputable def complete (before : Nat → Prop) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State) : Nat → Term := by
  classical
  exact fun q => if before q then values q else .literal (Interpretation.view frame state q)

theorem complete_known (before : Nat → Prop) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (q : Nat) (known : before q) : complete before values environment frame state q = values q := by
  classical
  simp [complete,known]

theorem complete_holds (before : Nat → Prop) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents before values environment frame state) :
    Represents (fun _ => True) (complete before values environment frame state) environment frame state := by
  classical
  intro q _ allowed
  by_cases known : before q
  · rw [complete_known before values environment frame state q known]
    exact holds q known allowed
  · simp [complete,known,Term.eval]

theorem compile_some (instruction : Instr) (left right : Nat → Term) (action : Scalar.Action)
    (compiled : Scalar.compile instruction left = some action) : ∃ other, Scalar.compile instruction right = some other := by
  cases instruction <;> simp only [Scalar.compile] at compiled ⊢
  all_goals first | contradiction | exact ⟨_,rfl⟩

theorem pure (before after : Nat → Prop) (instruction : Instr) (summary : SPromote.Static.Effects)
    (values next : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents before values environment frame state)
    (summaryEq : SPromote.Static.effects instruction = some summary)
    (inputs : ∀ q ∈ summary.uses, before q) (stack : before 33)
    (carried : ∀ action, Scalar.compile instruction values = some action → ∀ q, after q → ¬writes action q → before q)
    (checked : Symbolic.executeScalar instruction values = some next) :
    Represents after next environment frame (Arm64.exec instruction state) := by
  unfold Symbolic.executeScalar at checked
  cases compiled : Scalar.compile instruction values with
  | none => simp only [compiled] at checked; contradiction
  | some action =>
    simp only [compiled,Option.some.injEq] at checked
    subst next
    let completed := complete before values environment frame state
    obtain ⟨other,compiledOther⟩ := compile_some instruction values completed action compiled
    have result := Interpretation.pure (fun _ => True) (fun _ _ => True.intro) instruction completed
      ((Interpretation.normalized other).run completed) environment frame state
      (complete_holds before values environment frame state holds)
      (by simp [Symbolic.executeScalar,compiledOther,Interpretation.normalized])
    have equal := CompileDependencies.action instruction summary values completed action other environment summaryEq compiled compiledOther
      (fun q member => by dsimp only [completed]; rw [complete_known before values environment frame state q (inputs q member)])
      (by dsimp only [completed]; rw [complete_known before values environment frame state 33 stack])
    intro q member allowed
    change ((Interpretation.normalized action).run values q).eval environment = _
    rw [Interpretation.normalized_run]
    have outputEq := ActionDemand.run_equal values completed environment action other equal q (fun untouched => by
      dsimp only [completed]
      rw [complete_known before values environment frame state q (carried action compiled q member untouched)])
    rw [outputEq,←Interpretation.normalized_run]
    exact result q True.intro allowed

#print axioms pure
end SClean.PureDemand
