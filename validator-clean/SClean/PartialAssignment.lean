import SClean.AssignmentInterpretation

/-!
[inferred] An explicit register assignment requires old interpretations only
for carried outputs. A newly live destination is justified by its assigned
term, including pool ADRs and fresh call-link names.
-- @ref LLP 0002.003#34-producers — interpret explicit writes under changing liveness.
-/
namespace SClean.PartialAssignment
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem assign (before after : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (destination : Fin 31) (term : Term) (word : Addr)
    (holds : Represents before values environment frame state)
    (carried : ∀ q, after q → q ≠ destination.val → before q) (value : term.eval environment = word) :
    Represents after (Symbolic.update values destination.val term) environment frame (state.writeX (Recipe.reg destination) word) := by
  intro q member allowed
  rw [AssignmentInterpretation.view frame state destination word]
  unfold Symbolic.update
  by_cases hit : q = destination.val
  · rw [if_pos hit,if_pos hit]
    exact value
  · rw [if_neg hit,if_neg hit]
    exact holds q (carried q member hit) allowed

theorem adr (before after : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (destination : Fin 31) (offset : Addr) (term : Term)
    (holds : Represents before values environment frame state)
    (carried : ∀ q, after q → q ≠ destination.val → before q) (value : term.eval environment = state.pc+offset) :
    Represents after (Symbolic.update values destination.val term) environment frame
      (Arm64.exec (.adr false (Recipe.reg destination) offset) state) := by
  exact assign before after values environment frame state destination term (state.pc+offset) holds carried value

theorem call (before after : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (offset : Addr) (term : Term)
    (holds : Represents before values environment frame state)
    (carried : ∀ q, after q → q ≠ 30 → before q) (value : term.eval environment = state.pc+4) :
    Represents after (Symbolic.update values 30 term) environment frame (Arm64.exec (.branch true offset) state) := by
  exact assign before after values environment frame state 30 term (state.pc+4) holds carried value

#print axioms adr
end SClean.PartialAssignment
