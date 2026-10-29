import STune.Split.Values.Check
import STune.ScalarSound

/-!
[inferred] Ordinary scalar meanings exclude LR; saved links have a separate
origin interpretation. Dead or link inputs are completed before invoking the
existing fixed-ISA compiler theorem.
-- @ref LLP 0002.003#34-producers — interpret scalar recipes without equating code origins.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Environment := Variable → Addr
def Ordinary (q : Nat) : Prop := q < 34 ∧ q ≠ 30
def Holds (values : Nat → Term) (environment : Environment) (state : Arm64.State) : Prop :=
  SClean.Interpretation.Represents Ordinary values environment 0 state

theorem scalar_adapter (instruction : Instr) (values : Nat → Term) :
    Symbolic.scalar instruction values = SClean.Symbolic.executeScalar instruction values := by
  unfold Symbolic.scalar SClean.Symbolic.executeScalar
  cases SClean.Scalar.compile instruction values <;> rfl

theorem scalar_holds (instruction : Instr) (values next : Nat → Term)
    (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (form : scalarForm instruction = true)
    (checked : Symbolic.scalar instruction values = some next) :
    Holds next environment (Arm64.exec instruction state) := by
  unfold scalarForm at form
  cases found : SPromote.Static.effects instruction with
  | none => simp only [found] at form; contradiction
  | some effects =>
    simp only [found,Bool.and_eq_true] at form
    apply SClean.PureDemand.pure Ordinary Ordinary instruction effects values next environment 0 state holds found
    · intro q member
      change q < 34 ∧ q ≠ 30
      exact of_decide_eq_true (List.all_eq_true.mp form.1 q member)
    · exact ⟨by decide,by decide⟩
    · intro action compiled q member untouched
      exact member
    · rw [←scalar_adapter]
      exact checked

theorem holds_view (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (q : Nat)
    (allowed : q < 31 ∨ q = 32 ∨ q = 33) (ordinary : q ≠ 30) :
    (values q).eval environment = SClean.Expressions.view state q := by
  have small : q < 34 := by rcases allowed with less | rfl | rfl <;> omega
  have valid : SClean.Interpretation.valid q = true := by
    rcases allowed with less | rfl | rfl
    · simp [SClean.Interpretation.valid,SPromote.WordView.valid,less]
    · decide
    · decide
  have value := holds q ⟨small,ordinary⟩ valid
  rcases allowed with less | rfl | rfl
  · simpa [SClean.Interpretation.view,SPromote.WordView.view,SClean.Expressions.view,less,
      show q ≠ 33 by omega] using value
  · simpa [SClean.Interpretation.view,SPromote.WordView.view,SClean.Expressions.view] using value
  · simpa [SClean.Interpretation.view,SClean.Expressions.view] using value

theorem read_holds (values : Nat → Term) (environment : Environment) (state : Arm64.State)
    (holds : Holds values environment state) (register : Reg) (stack : Bool)
    (ordinary : register.toNat ≠ 30) :
    (SClean.Expressions.read values register stack).eval environment = state.readX register stack := by
  unfold SClean.Expressions.read Arm64.State.readX
  by_cases physical : register.toNat < 31
  · simp only [physical,↓reduceIte,↓reduceDIte]
    simpa only [SClean.Expressions.view,physical,↓reduceDIte] using
      holds_view values environment state holds register.toNat (Or.inl physical) ordinary
  · simp only [physical,↓reduceIte,↓reduceDIte]
    cases stack with
    | false => rfl
    | true => exact holds_view values environment state holds 33 (by simp) (by decide)

theorem address_holds (base : Reg) (mode : Address) (values : Nat → Term) (term : Term)
    (environment : Environment) (state : Arm64.State) (holds : Holds values environment state)
    (baseOrdinary : base.toNat ≠ 30)
    (indexOrdinary : ∀ register extend amount, mode = .reg register extend amount → register.toNat ≠ 30)
    (checked : Symbolic.address base mode values = some term) :
    term.eval environment = (Arm64.address state base mode).1 := by
  cases mode with
  | offset off =>
    by_cases isZero : off = 0
    · subst off
      simp only [Symbolic.address,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Arm64.address,read_holds values environment state holds base true baseOrdinary]
    · simp only [Symbolic.address,isZero,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,
        read_holds values environment state holds base true baseOrdinary,Arm64.address,Lower.add_value]
  | reg register extension amount =>
    have ordinary := indexOrdinary register extension amount rfl
    cases extension <;> simp only [Symbolic.address] at checked
    all_goals first | contradiction | skip
    cases checked
    simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Arm64.shift,
      read_holds values environment state holds base true baseOrdinary,
      read_holds values environment state holds register false ordinary,Arm64.address,Arm64.extend,Lower.add_value]
  | pre off | post off => contradiction

#print axioms scalar_holds
#print axioms address_holds
end STune.Split.Values
