import SClean.WriteDefinitions

/-!
[inferred] Dead pure results have no semantic obligation. Only carried live
locations are retained; the compiler's written-location shape is independent
of values, including the SP and flag cases.
-- @ref LLP 0002.003#34-producers — justify discarding outputs by checked write sets.
-/
namespace SClean.Unwritten
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions ActionDemand
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem unchanged (action : Scalar.Action) (values : Nat → Term) (q : Nat) (untouched : ¬ActionDemand.writes action q) :
    action.run values q = values q := by
  unfold ActionDemand.writes at untouched
  unfold Scalar.Action.run Scalar.write Scalar.set
  cases flags : action.flags with
  | none =>
    simp only [flags,Option.isSome_none,Bool.false_eq_true,and_false,false_or] at untouched
    by_cases physical : action.destination.toNat < 31
    · simp_all
    · simp only [if_neg physical]
      cases stack : action.stack <;> simp_all
  | some term =>
    simp only [flags,Option.isSome_some,and_true,not_or] at untouched
    by_cases physical : action.destination.toNat < 31
    · simp_all
    · simp only [if_neg physical]
      cases stack : action.stack <;> simp_all

theorem normalized (action : Scalar.Action) (q : Nat) : ActionDemand.writes (Interpretation.normalized action) q ↔ ActionDemand.writes action q := by
  cases action.flags <;> simp [ActionDemand.writes,Interpretation.normalized]

theorem shape (instruction : Instr) (left right : Nat → Term) (a b : Scalar.Action)
    (leftEq : Scalar.compile instruction left = some a) (rightEq : Scalar.compile instruction right = some b) (q : Nat) :
    ActionDemand.writes a q ↔ ActionDemand.writes b q := by
  cases instruction <;> simp only [Scalar.compile] at leftEq rightEq
  all_goals first | contradiction | (cases leftEq; cases rightEq; simp [ActionDemand.writes])

theorem inactive (before after : Nat → Prop) (instruction : Instr) (values next : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents before values environment frame state) (carried : ∀ q, after q → before q)
    (untouched : ∀ action, Scalar.compile instruction values = some action → ∀ q, after q → ¬ActionDemand.writes action q)
    (checked : Symbolic.executeScalar instruction values = some next) :
    Represents after next environment frame (Arm64.exec instruction state) := by
  unfold Symbolic.executeScalar at checked
  cases compiled : Scalar.compile instruction values with
  | none => simp only [compiled] at checked; contradiction
  | some action =>
    simp only [compiled,Option.some.injEq] at checked
    subst next
    let completed := PureDemand.complete before values environment frame state
    obtain ⟨other,compiledOther⟩ := PureDemand.compile_some instruction values completed action compiled
    have result := Interpretation.pure (fun _ => True) (fun _ _ => True.intro) instruction completed
      ((Interpretation.normalized other).run completed) environment frame state
      (PureDemand.complete_holds before values environment frame state holds)
      (by simp [Symbolic.executeScalar,compiledOther,Interpretation.normalized])
    intro q member allowed
    have leftUnwritten := untouched action compiled q member
    have rightUnwritten : ¬ActionDemand.writes other q := fun written => leftUnwritten ((shape instruction values completed action other compiled compiledOther q).mpr written)
    have leftNorm : ¬ActionDemand.writes (Interpretation.normalized action) q := fun written => leftUnwritten ((normalized action q).mp written)
    have rightNorm : ¬ActionDemand.writes (Interpretation.normalized other) q := fun written => rightUnwritten ((normalized other q).mp written)
    change ((Interpretation.normalized action).run values q).eval environment = _
    rw [unchanged _ _ _ leftNorm]
    have output := result q True.intro allowed
    rw [unchanged _ _ _ rightNorm] at output
    dsimp only [completed] at output
    rw [PureDemand.complete_known before values environment frame state q (carried q member)] at output
    exact output

#print axioms inactive
end SClean.Unwritten
