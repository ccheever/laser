import SClean.ValueInterpretation
import SPromote.MemoryMachine

/-!
[inferred] Fresh symbolic load names denote actual scalar memory reads.
Extending the joint valuation preserves prior expressions on both machines;
a removed load changes only the source interpretation.
-- @ref LLP 0002.003#34-producers — prove the memory oracle's value, rather than accepting a producer equality.
-/
namespace SClean.LoadInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def value (state : Arm64.State) (size : Arm64.Size) (base : Fin 31) (offset : Addr) : Addr :=
  (state.mem.readLE (state.x base+offset) size.bytes).setWidth 64

theorem view (frame : Addr) (state : Arm64.State) (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (q : Nat) :
    Interpretation.view frame (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) state) q =
      (if q = destination.val then value state size base offset else Interpretation.view frame state q) := by
  by_cases stack : q = 33
  · subst q
    have other : (33 : Nat) ≠ destination.val := by have := destination.isLt; omega
    simp only [Interpretation.view,↓reduceIte,other,↓reduceIte]
    rw [Recipe.load_offset state size destination base offset scalar]
    simp [Arm64.State.writeX,destination.isLt]
  · simp only [Interpretation.view,stack,↓reduceIte]
    rw [SPromote.MemoryMachine.scalar_load_view frame 3238 state size destination base offset scalar]
    unfold SPromote.Placement.write value
    split
    · rfl
    · rfl

theorem preserve (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment) (index : Nat)
    (stable : Stability.Values index values) (frame : Addr) (state : Arm64.State)
    (holds : Represents tracked values environment frame state) (new : Environment) :
    Represents tracked values (extend environment index new) frame state := by
  intro q member allowed
  rw [old_eval environment index new (values q) (stable q)]
  exact holds q member allowed

theorem load (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment) (index : Nat)
    (stable : Stability.Values index values) (frame : Addr) (state : Arm64.State)
    (holds : Represents tracked values environment frame state) (size : Arm64.Size) (destination base : Fin 31)
    (offset : Addr) (scalar : size ≠ .q) (new : Environment)
    (read : new ⟨2,index,0⟩ = value state size base offset) :
    Represents tracked (Symbolic.update values destination.val (Symbolic.atom 2 index 0))
      (extend environment index new) frame
      (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) state) := by
  intro q member allowed
  rw [view frame state size destination base offset scalar]
  unfold Symbolic.update
  by_cases hit : q = destination.val
  · subst q
    simp only [↓reduceIte]
    exact (new_eval environment index new 2 0 (by decide)).trans read
  · simp only [hit,↓reduceIte]
    exact preserve tracked values environment index stable frame state holds new q member allowed

theorem paired (tracked : Nat → Prop) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (stableSource : Stability.Values index values.source) (stableTarget : Stability.Values index values.target)
    (frame : Addr) (source target : Arm64.State)
    (left : Represents tracked values.source environment frame source)
    (right : Represents tracked values.target environment frame target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (equal : value source size base offset = value target size base offset) :
    ∃ nextEnvironment,
      Represents tracked (Symbolic.update values.source destination.val (Symbolic.atom 2 index 0)) nextEnvironment frame
        (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source) ∧
      Represents tracked (Symbolic.update values.target destination.val (Symbolic.atom 2 index 0)) nextEnvironment frame
        (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) := by
  let new : Environment := fun _ => value source size base offset
  exact ⟨extend environment index new,
    load tracked values.source environment index stableSource frame source left size destination base offset scalar new rfl,
    load tracked values.target environment index stableTarget frame target right size destination base offset scalar new equal⟩

#print axioms load
#print axioms paired
end SClean.LoadInterpretation
