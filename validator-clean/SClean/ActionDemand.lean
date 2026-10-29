import SClean.CompileDependencies

/-!
[inferred] A symbolic write overwrites its destination independently of the
old destination value. Completion of dead inputs therefore requires equality
only at carried outputs.
-- @ref LLP 0002.003#34-producers — make scalar liveness independent of an artificial whole-register interpretation.
-/
namespace SClean.ActionDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions CompileDependencies
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def writes (action : Scalar.Action) (q : Nat) : Prop :=
  (q = 32 ∧ action.flags.isSome = true) ∨
  (if action.destination.toNat < 31 then q = action.destination.toNat else action.stack = true ∧ q = 33)

theorem write_equal (left right : Nat → Term) (environment : Environment) (destination : Reg) (stack : Bool)
    (a b : Term) (value : a.eval environment = b.eval environment) (q : Nat)
    (carried : (if destination.toNat < 31 then q ≠ destination.toNat else ¬(stack = true ∧ q = 33)) →
      (left q).eval environment = (right q).eval environment) :
    (Scalar.write left destination a stack q).eval environment = (Scalar.write right destination b stack q).eval environment := by
  unfold Scalar.write Scalar.set
  by_cases physical : destination.toNat < 31
  · simp only [physical,↓reduceIte]
    by_cases hit : q = destination.toNat
    · simp [hit,value]
    · simp only [hit,↓reduceIte]
      exact carried (by simpa only [physical,↓reduceIte] using hit)
  · simp only [physical,↓reduceIte]
    cases stack with
    | false => exact carried (by simp [physical])
    | true =>
      by_cases hit : q = 33
      · simp [hit,value]
      · simp only [hit,↓reduceIte]
        exact carried (by simp [physical,hit])

theorem run_equal (left right : Nat → Term) (environment : Environment) (a b : Scalar.Action)
    (same : Evaluated a environment = Evaluated b environment) (q : Nat)
    (carried : ¬ writes a q → (left q).eval environment = (right q).eval environment) :
    (a.run left q).eval environment = (b.run right q).eval environment := by
  simp only [Evaluated,Prod.mk.injEq] at same
  obtain ⟨destination,stack,value,flags⟩ := same
  unfold Scalar.Action.run
  cases af : a.flags with
  | none =>
    cases bf : b.flags with
    | none =>
      simp only [af,bf]
      rw [←destination,←stack]
      apply write_equal left right environment a.destination a.stack _ _ value q
      intro untouched
      apply carried
      simp only [writes,af,Option.isSome_none,Bool.false_eq_true,and_false,false_or]
      by_cases physical : a.destination.toNat < 31 <;> simpa [physical] using untouched
    | some term => simp [af,bf] at flags
  | some term =>
    cases bf : b.flags with
    | none => simp [af,bf] at flags
    | some other =>
      have flagValue : term.eval environment = other.eval environment := by simpa only [af,bf,Option.map_some,Option.some.injEq] using flags
      simp only [af,bf,Scalar.set]
      by_cases hit : q = 32
      · simp [hit,flagValue]
      · simp only [hit,↓reduceIte]
        rw [←destination,←stack]
        apply write_equal left right environment a.destination a.stack _ _ value q
        intro untouched
        apply carried
        simp only [writes,hit,false_and,false_or]
        by_cases physical : a.destination.toNat < 31 <;> simpa [physical] using untouched

#print axioms run_equal
end SClean.ActionDemand
