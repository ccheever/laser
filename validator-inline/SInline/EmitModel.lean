import SInline.Emit
import SInline.Operational

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — private snapshot cells do not change the emitted token model.
namespace SInline.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.EmitProof Hoare Showcase.FragmentV1.Lexer.Simple

def PublicEq (s t : State) : Prop := s.mem = t.mem ∧ s.initialized = t.initialized ∧ s.accesses = t.accesses

private def view (s : State) : State := {mem := s.mem,initialized := s.initialized,accesses := s.accesses}

private theorem flat_view (a : EntryInput) (before : State) (s : LexState) (kind begin finish col : Nat) :
    PublicEq (flatModel a before s kind begin finish col) (flatModel a (view before) s kind begin finish col) := by
  unfold flatModel
  split <;> exact ⟨rfl,rfl,rfl⟩

theorem flat_public (a : EntryInput) (before after : State) (s : LexState) (kind begin finish col : Nat)
    (same : PublicEq before after) :
    PublicEq (flatModel a before s kind begin finish col) (flatModel a after s kind begin finish col) := by
  have views : view before = view after := by
    unfold view
    rw [same.1,same.2.1,same.2.2]
  have left := flat_view a before s kind begin finish col
  have right := flat_view a after s kind begin finish col
  rw [views] at left
  exact ⟨left.1.trans right.1.symm,left.2.1.trans right.2.1.symm,left.2.2.trans right.2.2.symm⟩

theorem tokens_of_public (a : EntryInput) (before after : Config)
    (frame : after.frame = before.frame) (same : PublicEq after.state before.state)
    (tokens : Tokens a before) : Tokens a after := by
  simpa only [Tokens,Context,frame,same.1,same.2.1] using tokens

theorem flat_bytes (a : EntryInput) (before after : State) (s : LexState) (kind begin finish col : Nat)
    (same : Operational.PublicState before after) :
    Operational.PublicState (flatModel a before s kind begin finish col) (flatModel a after s kind begin finish col) := by
  by_cases zero : s.nref = 0
  · constructor <;> simp only [flatModel,zero,ite_true,storeToken,storedState,recordAccess,State.markInitialized,
      same.memory,same.initialized]
  · constructor <;> simp only [flatModel,zero,ite_false,same.memory,same.initialized]

#print axioms flat_public
end SInline.Emit
