import STune.Split.Memory.Metadata
import SClean.StoreInterpretation

/-!
[inferred] Actual equal reads give the fresh name a common interpretation.
A load into LR and a call leave every ordinary scalar interpretation intact;
their concrete code pointers belong to the separate link relation.
-- @ref LLP 0002.003#34-producers — give each fresh load name a real memory value.
-/
namespace STune.Split.Memory.ScalarMeaning
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem not_link (q : Nat) (member : Data q) : q ≠ 30 := by
  rcases member with h | rfl | rfl <;> omega

theorem term_stable (index : Nat) (term : Term) (checked : Metadata.termStable index term = true) : Stable index term := by
  induction term with
  | literal value => exact literal_stable index value
  | input symbol =>
    apply input_stable index symbol
    change symbol.kind ∈ [0,1,3,4] ∨ symbol.index < index
    exact of_decide_eq_true checked
  | apply operation a b c d ia ib ic id =>
    simp only [Metadata.termStable,Bool.and_eq_true] at checked
    intro left right agrees
    simp only [Term.eval,(ia checked.1.1.1) left right agrees,(ib checked.1.1.2) left right agrees,
      (ic checked.1.2) left right agrees,(id checked.2) left right agrees]

theorem values_stable (index : Nat) (values : Nat → Term) (checked : Metadata.valuesStable index values = true) :
    ∀ q, Data q → Stable index (values q) := by
  intro q member
  have raw := Array.all_eq_true.mp checked q (by simpa only [Array.size_range] using small q member)
  rw [Array.getElem_range] at raw
  exact term_stable index (values q) raw

theorem extend_represents (values : Nat → Term) (environment : Environment) (index : Nat)
    (stable : ∀ q, Data q → Stable index (values q)) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (new : Environment) :
    Represents values (extend environment index new) frame state := by
  intro q member allowed
  rw [old_eval environment index new (values q) (stable q member)]
  exact holds q member allowed

theorem load (values : Nat → Term) (environment : Environment) (index : Nat)
    (stable : ∀ q, Data q → Stable index (values q)) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (size : Size) (destination : Fin 31)
    (base : Reg) (mode : Address) (scalar : size ≠ .q) (modePlain : plain mode)
    (new : Environment) (read : new ⟨2,index,0⟩ = loadValue state size base mode) :
    Represents (SClean.Symbolic.update values destination.val (SClean.Symbolic.atom 2 index 0))
      (extend environment index new) frame
      (Arm64.exec (.memory true size (Recipe.reg destination) base mode) state) := by
  intro q member allowed
  rw [load_view frame state size destination base mode scalar modePlain]
  unfold SClean.Symbolic.update
  by_cases hit : q = destination.val
  · subst q
    simp only [↓reduceIte]
    exact (new_eval environment index new 2 0 (by decide)).trans read
  · simp only [hit,↓reduceIte]
    exact extend_represents values environment index stable frame state holds new q member allowed

theorem load_link (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (size : Size) (base : Reg) (mode : Address)
    (scalar : size ≠ .q) (modePlain : plain mode) (term : Term) :
    Represents (SClean.Symbolic.update values 30 term) environment frame
      (Arm64.exec (.memory true size 30 base mode) state) := by
  intro q member allowed
  have notLink := not_link q member
  rw [show (30 : Reg) = Recipe.reg (30 : Fin 31) from rfl,load_view frame state size 30 base mode scalar modePlain]
  simp only [SClean.Symbolic.update,show (30 : Fin 31).val = 30 from rfl,notLink,↓reduceIte]
  exact holds q member allowed

theorem call (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (offset : Addr) (term : Term) :
    Represents (SClean.Symbolic.update values 30 term) environment frame (Arm64.exec (.branch true offset) state) := by
  intro q member allowed
  have notLink := not_link q member
  change (SClean.Symbolic.update values 30 term q).eval environment =
    SClean.Interpretation.view frame (state.writeX 30 (state.pc+4)) q
  rw [show (30 : Reg) = Recipe.reg (30 : Fin 31) from rfl,SClean.AssignmentInterpretation.view frame state 30 (state.pc+4)]
  simp only [SClean.Symbolic.update,show (30 : Fin 31).val = 30 from rfl,notLink,↓reduceIte]
  exact holds q member allowed

theorem store (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : Represents values environment frame state) (size : Size) (input base : Reg) (mode : Address)
    (scalar : size ≠ .q) (modePlain : plain mode) :
    Represents values environment frame (Arm64.exec (.memory false size input base mode) state) := by
  intro q member allowed
  rw [store_state state size input base mode scalar modePlain,
    SClean.StoreInterpretation.small_view frame state _ _ q (by have := small q member; omega)]
  exact holds q member allowed

#print axioms load
#print axioms call
#print axioms store
end STune.Split.Memory.ScalarMeaning
