import SClean.OrdinaryStability
import SClean.ControlExecution
import SPromote.AdrBoundary

/-!
[inferred] Interpret explicit register assignments for pool ADRs and calls.
Pool atoms have fixed meanings; newly born LR atoms have distinct source and
target meanings connected by the checked position map.
-- @ref LLP 0002.003#34-producers — retain code/pool origins instead of equating relocated addresses.
-/
namespace SClean.AssignmentInterpretation
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation
open Expressions (Term)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem view (frame : Addr) (state : Arm64.State) (destination : Fin 31) (word : Addr) (q : Nat) :
    Interpretation.view frame (state.writeX (Recipe.reg destination) word) q =
      (if q = destination.val then word else Interpretation.view frame state q) := by
  by_cases stack : q = 33
  · subst q
    have other : (33 : Nat) ≠ destination.val := by have := destination.isLt; omega
    simp [Interpretation.view,Arm64.State.writeX,destination.isLt,other]
  · simp only [Interpretation.view,stack,↓reduceIte,SPromote.WordView.write_register]
    unfold SPromote.Placement.write
    split <;> rfl

theorem assign (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (destination : Fin 31) (term : Term) (word : Addr)
    (holds : Represents tracked values environment frame state) (value : term.eval environment = word) :
    Represents tracked (Symbolic.update values destination.val term) environment frame (state.writeX (Recipe.reg destination) word) := by
  intro q member allowed
  rw [view frame state destination word]
  unfold Symbolic.update
  by_cases hit : q = destination.val
  · rw [if_pos hit,if_pos hit]
    exact value
  · rw [if_neg hit,if_neg hit]
    exact holds q member allowed

theorem pc (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (pc : Addr) (holds : Represents tracked values environment frame state) :
    Represents tracked values environment frame {state with pc := pc} := holds

theorem adr (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (destination : Fin 31) (offset : Addr) (term : Term)
    (holds : Represents tracked values environment frame state)
    (value : term.eval environment = state.pc+offset) :
    Represents tracked (Symbolic.update values destination.val term) environment frame
      (Arm64.exec (.adr false (Recipe.reg destination) offset) state) := by
  apply pc tracked _ environment frame (state.writeX (Recipe.reg destination) (state.pc+offset)) (state.pc+4)
  exact assign tracked values environment frame state destination term (state.pc+offset) holds value

theorem call (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (offset : Addr) (term : Term)
    (holds : Represents tracked values environment frame state) (value : term.eval environment = state.pc+4) :
    Represents tracked (Symbolic.update values 30 term) environment frame (Arm64.exec (.branch true offset) state) := by
  apply pc tracked _ environment frame (state.writeX 30 (state.pc+4)) (state.pc+offset)
  exact assign tracked values environment frame state 30 term (state.pc+4) holds value

#print axioms assign
#print axioms adr
#print axioms call
end SClean.AssignmentInterpretation
