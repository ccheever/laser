import STune.Symbolic
import SClean.Interpretation

/-! [inferred] Close generic scalar and indexed-address interpretation using
existing ISA semantics. These are reusable inputs to the four semantic rows.
-- @ref LLP 0002.003#34-producers — symbolic equalities denote real scalar/address equalities.
-/
namespace STune.ScalarSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem scalar (instruction : Instr) (values next : Nat → Term) (environment : Variable → Addr)
    (state : Arm64.State) (holds : Holds values environment state)
    (checked : Symbolic.scalar instruction values = some next) :
    Holds next environment (Arm64.exec instruction state) := by
  unfold Symbolic.scalar at checked
  cases compiled : SClean.Scalar.compile instruction values with
  | none => simp only [compiled,Bind.bind,Option.bind] at checked; contradiction
  | some action =>
    simp only [compiled,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
    subst next
    have actual := SClean.Scalar.compile_holds instruction values environment state action compiled holds
    intro q allowed
    exact (SClean.Interpretation.normalized_run action values environment q).trans (actual q allowed)

theorem address (base : Reg) (mode : Address) (values : Nat → Term) (term : Term)
    (environment : Variable → Addr) (state : Arm64.State) (holds : Holds values environment state)
    (checked : Symbolic.address base mode values = some term) :
    term.eval environment = (Arm64.address state base mode).1 := by
  cases mode with
  | offset off =>
    by_cases isZero : off = 0
    · subst off
      simp only [Symbolic.address,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Arm64.address,read_eval values environment state holds]
    · simp only [Symbolic.address,isZero,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,
        read_eval values environment state holds,Arm64.address,Lower.add_value]
  | reg register extension amount =>
    cases extension <;> simp only [Symbolic.address] at checked
    all_goals first | contradiction | skip
    cases checked
    simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Arm64.shift,
      read_eval values environment state holds,Arm64.address,Arm64.extend,Lower.add_value]
  | pre off | post off => contradiction

#print axioms scalar
#print axioms address
end STune.ScalarSound
