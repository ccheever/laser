import STune.Split.Control.Scalars

/-!
[inferred] Indexed address recipes use only data registers and SP. Their
interpretation does not equate source and target saved-link values.
-- @ref LLP 0002.003#34-producers — derive effective addresses from actual operand values.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def readData (register : Reg) : Prop := register.toNat ≠ 30

theorem read_data (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : DataHolds values environment state) (register : Reg) (stack : Bool)
    (ordinary : readData register) :
    (read values register stack).eval environment = state.readX register stack := by
  unfold SClean.Expressions.read Arm64.State.readX
  by_cases physical : register.toNat < 31
  · simp only [physical,↓reduceIte,↓reduceDIte]
    have found := holds register.toNat ⟨Or.inl physical,ordinary⟩
    simpa only [view,physical,↓reduceDIte] using found
  · simp only [physical,↓reduceIte,↓reduceDIte]
    cases stack with
    | false => rfl
    | true => exact holds 33 ⟨Or.inr (Or.inr rfl),by decide⟩

def addressData (base : Reg) (mode : Address) : Prop :=
  readData base ∧ match mode with
    | .reg register .. => readData register
    | _ => True

theorem address_data (base : Reg) (mode : Address) (values : Nat → Term) (term : Term)
    (environment : Variable → Addr) (state : Arm64.State) (holds : DataHolds values environment state)
    (ordinary : addressData base mode)
    (checked : Symbolic.address base mode values = some term) :
    term.eval environment = (Arm64.address state base mode).1 := by
  cases mode with
  | offset off =>
    by_cases isZero : off = 0
    · subst off
      simp only [Symbolic.address,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Arm64.address,read_data values environment state holds base true ordinary.1]
    · simp only [Symbolic.address,isZero,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,
        read_data values environment state holds base true ordinary.1,Arm64.address,Lower.add_value]
  | reg register extension amount =>
    cases extension <;> simp only [Symbolic.address] at checked
    all_goals first | contradiction | skip
    cases checked
    simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Arm64.shift,
      read_data values environment state holds base true ordinary.1,
      read_data values environment state holds register false ordinary.2,
      Arm64.address,Arm64.extend,Lower.add_value]
  | pre off | post off => contradiction

#print axioms address_data
end STune.Split.Control
