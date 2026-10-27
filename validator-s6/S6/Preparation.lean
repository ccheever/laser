import S6.SurfaceLemmas
import Validator.Showcase.FragmentV1Rules.ControlEval

/-!
[inferred] Compositional simulation rules for the producer's eager snapshots and
conditional preparation. Operand/body simulations are hypotheses, as in an
ordinary compiler preservation induction; source function completion is not.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — reusable S6 elaboration simulations.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Hoare.Symbolic
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

def ScalarRep : Val → Value → Prop
  | .scalar _ v, w => v = w
  | .bool b, .bool c => b = c
  | _, _ => False

/-- The source argument is evaluated once and bound by its written parameter
name. The IR snapshot may use any fresh temporary name. -/
theorem eager_predicate_simulation
    (lookup : p.find? (·.name == name) = some fn)
    (params : fn.params = [⟨binder,ty,false⟩]) (body : fn.body = [.result rhs])
    (argument : eval layouts p fuel c actual = .ok sourceArg)
    (snapshot : execControl atom locals readonly lengths env (.assign temporary irActual) =
      .ok ((temporary,irArg)::env,.normal))
    (expanded : ∀ final out,
      execControl atom locals readonly lengths ((temporary,irArg)::env) expansion = .ok (final,.normal) →
      read final resultName = .ok out →
      ∃ sourceOut, eval layouts p fuel {c with locals := [(binder,sourceArg)]} rhs = .ok sourceOut ∧
        ScalarRep sourceOut out)
    (completed : execControl atom locals readonly lengths env
      (.seq (.assign temporary irActual) expansion) = .ok (final,.normal))
    (result : read final resultName = .ok out) :
    ∃ sourceOut, eval layouts p (fuel+1) c (.call name [actual]) = .ok sourceOut ∧ ScalarRep sourceOut out := by
  have inner : execControl atom locals readonly lengths ((temporary,irArg)::env) expansion =
      .ok (final,.normal) := by
    rw [execControl,snapshot] at completed
    exact completed
  obtain ⟨sourceOut,sourceRun,representation⟩ := expanded final out inner result
  exact ⟨sourceOut,(predicate_expansion lookup params body argument).trans sourceRun,representation⟩

/-- A generated result temporary/test branch implements a source short-circuit.
Only the selected right operand needs a simulation derivation. -/
theorem short_circuit_preparation
    (left : eval layouts p fuel c lhs = .ok (.bool b))
    (prep : execControl atom locals readonly lengths env setup = .ok (middle,.normal))
    (test : Validator.Showcase.FragmentV1.Hoare.Symbolic.eval middle lengths condition = .ok (.bool b))
    (right : b = true → execControl atom locals readonly lengths middle yes = .ok (final,.normal) →
      read final output = .ok (.bool result) → eval layouts p fuel c rhs = .ok (.bool result))
    (skipped : b = false → execControl atom locals readonly lengths middle no = .ok (final,.normal) →
      read final output = .ok (.bool result) → result = false)
    (completed : execControl atom locals readonly lengths env (.ite setup condition yes no) = .ok (final,.normal))
    (outputValue : read final output = .ok (.bool result)) :
    eval layouts p (fuel+1) c (.binary .andThen lhs rhs) = .ok (.bool result) := by
  have branch : execControl atom locals readonly lengths middle (if b then yes else no) = .ok (final,.normal) := by
    rw [execControl,prep] at completed
    simp only [Bind.bind,Except.bind,test,Value.asBool,Pure.pure,Except.pure] at completed
    cases b <;> exact completed
  rw [short_circuit_and left]
  cases hb : b with
  | false =>
    have h := skipped hb (by simpa only [hb,Bool.false_eq_true,↓reduceIte] using branch) outputValue
    rw [h]
    rfl
  | true =>
    have h := right hb (by simpa only [hb,↓reduceIte] using branch) outputValue
    simp [h,lift,Val.asBool,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms eager_predicate_simulation
#print axioms short_circuit_preparation
end S6.Surface
