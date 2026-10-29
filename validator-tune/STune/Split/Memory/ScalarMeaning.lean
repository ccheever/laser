import STune.Split.Memory.ScalarReplay
import STune.Split.Memory.Interpretation
import SClean.PureDemand

/-!
[inferred] All ordinary scalar values have actual meanings inside a block.
Only its boundary shares the values demanded on both sides. LR is represented
by the independent code-address relation, and memory stays byte-based.
-- @ref LLP 0002.003#34-producers — interpret local scalar recipes without equating dead register values.
-/
namespace STune.Split.Memory.ScalarMeaning
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Data (q : Nat) : Prop := (q < 31 ∧ q ≠ 30) ∨ q = 32 ∨ q = 33
instance (q : Nat) : Decidable (Data q) := by unfold Data; infer_instance
abbrev Represents := SClean.Interpretation.Represents Data

theorem small (q : Nat) (tracked : Data q) : q < 34 := by rcases tracked with h | rfl | rfl <;> omega

theorem ordinary (r : Fin 31) (notLink : r.val ≠ 30) : Data r.val := Or.inl ⟨r.isLt,notLink⟩

theorem register (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (r : Fin 31) (notLink : r.val ≠ 30) :
    (values r.val).eval environment = state.x r := by
  have represented := holds r.val (ordinary r notLink) (by simp [valid,SPromote.WordView.valid,r.isLt])
  simpa only [SClean.Interpretation.view,SPromote.WordView.view,r.isLt,↓reduceDIte,
    show r.val ≠ 33 by have := r.isLt; omega,↓reduceIte] using represented

theorem read (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (r : Reg) (stack : Bool) (notLink : r.toNat ≠ 30) :
    (SClean.Expressions.read values r stack).eval environment = state.readX r stack := by
  unfold SClean.Expressions.read Arm64.State.readX
  by_cases physical : r.toNat < 31
  · simp only [physical,↓reduceIte,↓reduceDIte]
    exact register values environment frame state holds ⟨r.toNat,physical⟩ notLink
  · simp only [physical,↓reduceIte,↓reduceDIte]
    cases stack with
    | false => rfl
    | true =>
      have represented := holds 33 (by simp [Data]) (by decide +kernel)
      simpa only [SClean.Interpretation.view,↓reduceIte] using represented

theorem pure (instruction : Instr) (summary : SPromote.Static.Effects)
    (values next : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state)
    (raw : SPromote.Static.effects instruction = some summary)
    (uses : ∀ q ∈ summary.uses, Data q)
    (checked : Symbolic.scalar instruction values = some next) :
    Represents next environment frame (Arm64.exec instruction state) := by
  apply SClean.PureDemand.pure Data Data instruction summary values next environment frame state holds
    raw uses (by simp [Data]) (fun _ _ _ member _ => member)
  unfold Symbolic.scalar at checked
  unfold SClean.Symbolic.executeScalar
  cases compiled : SClean.Scalar.compile instruction values <;> simpa [compiled] using checked

theorem address (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (base : Reg) (mode : Address) (term : Term)
    (ordinaryBase : base.toNat ≠ 30)
    (ordinaryIndex : ∀ r extension amount, mode = .reg r extension amount → r.toNat ≠ 30)
    (checked : Symbolic.address base mode values = some term) :
    term.eval environment = (Arm64.address state base mode).1 := by
  cases mode with
  | offset off =>
    by_cases isZero : off = 0
    · subst off
      simp only [Symbolic.address,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Arm64.address,read values environment frame state holds base true ordinaryBase]
    · simp only [Symbolic.address,isZero,↓reduceIte,Option.some.injEq] at checked
      subst term
      simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,
        read values environment frame state holds base true ordinaryBase,Arm64.address,Lower.add_value]
  | reg r extension amount =>
    have index := read values environment frame state holds r false (ordinaryIndex r extension amount rfl)
    cases extension <;> simp only [Symbolic.address] at checked
    all_goals first | contradiction | skip
    cases checked
    simp [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Arm64.shift,
      read values environment frame state holds base true ordinaryBase,index,Arm64.address,Arm64.extend,Lower.add_value]
  | pre off | post off => contradiction

theorem snapshot_source (values : ScalarReplay.Pair) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values.source environment frame state) :
    Represents (ScalarReplay.interpret (ScalarReplay.snapshot values)).source environment frame state := by
  intro q member allowed
  have bound := small q member
  change (((Array.range 34).map (fun r => Boolean.canonical (values.source r)))[q]?.getD zero).eval environment = _
  rw [Array.getElem?_eq_getElem (by simpa using bound),Option.getD_some,Array.getElem_map,Array.getElem_range,
    Boolean.canonical_eval]
  exact holds q member allowed

theorem snapshot_target (values : ScalarReplay.Pair) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values.target environment frame state) :
    Represents (ScalarReplay.interpret (ScalarReplay.snapshot values)).target environment frame state := by
  intro q member allowed
  have bound := small q member
  change (((Array.range 34).map (fun r => Boolean.canonical (values.target r)))[q]?.getD zero).eval environment = _
  rw [Array.getElem?_eq_getElem (by simpa using bound),Option.getD_some,Array.getElem_map,Array.getElem_range,
    Boolean.canonical_eval]
  exact holds q member allowed

#print axioms pure
#print axioms address
#print axioms snapshot_source
end STune.Split.Memory.ScalarMeaning
