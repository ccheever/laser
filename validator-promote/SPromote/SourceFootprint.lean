import SPromote.SourceExecution
import SPromote.AccessClass

/-!
[inferred] The needed source-footprint obligation is a property of actual
encoded prefixes, separate from their permission/initialization safety.
-- @ref LLP 0002.003#118-s4-the-route — state and consume the precise remaining source scope interface.
-/
namespace SPromote.SourceFootprint
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def Scoped (frame code : Addr) (fuel : Nat) (source : FragmentV1Machine.State) : Prop :=
  ∀ k, k < fuel → ∀ state, FragmentV1Machine.run k source = some state →
    ∀ instruction, Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some instruction →
      AccessClass.Primitive frame code Context.proposal.taken instruction state

theorem tail (frame code : Addr) (fuel : Nat) (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (decoded : Arm64.decode (source.machine.mem.readLE source.machine.pc 4) = some instruction)
    (scope : Scoped frame code (fuel+1) source) : Scoped frame code fuel (Word.exec instruction source) := by
  intro k bound state run next decodedNext
  have combined : FragmentV1Machine.run (k+1) source = some state := by
    change (FragmentV1Machine.step source).bind (FragmentV1Machine.run k) = some state
    rw [Word.step_eq source instruction decoded]
    exact run
  exact scope (k+1) (by omega) state combined next decodedNext

theorem path (frame code : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (decoded : Word.Decodes instructions source) (scope : Scoped frame code instructions.length source) :
    AccessClass.Path frame code Context.proposal.taken instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction rest ih =>
    exact ⟨scope 0 (by simp) source rfl instruction decoded.1,
      ih (Word.exec instruction source) decoded.2 (tail frame code rest.length source instruction decoded.1 scope)⟩

#print axioms path
end SPromote.SourceFootprint
