/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedJumps.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedJump
import S4Homes.Recipe.Control.PreparationSupport
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

/-!
[inferred] Successful source compilation rules out escaping loop preparations;
all break and continue transitions therefore use the scoped jump entry.
-- @ref LLP 0002.003#118-s4-the-route — retain public scope for ordinary jump rows.
-/
namespace SClean.Split.Values.Source.ScopedJumps
open SPromote
open Validator
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes
set_option maxRecDepth 1000000
set_option maxHeartbeats 300000
set_option backward.isDefEq.respectTransparency false

theorem jumps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) :
    ∀ (a : EntryInput) ir next source, S4Homes.StateRel p image a ir source →
      R3.AtStatement R3.JumpStatement ir → step p ir = .next next → ∀ frame codeBase,
      ∃ target, PublicSegments.Segment image frame codeBase source target ∧ S4Homes.StateRel p image a next target := by
  intro a ir next source related selected stepped frame codeBase
  obtain ⟨statement,rest,selected,todo⟩ := selected
  have choice : ∃ continue_ : Bool, statement = if continue_ then .continueLoop else .breakLoop := by
    cases selected
    · exact ⟨false,rfl⟩
    · exact ⟨true,rfl⟩
  obtain ⟨continue_,rfl⟩ := choice
  obtain ⟨destination,exited,successor⟩ := Simulation.Statements.exit_source p ir next rest continue_
    (by simpa only [←todo] using stepped)
  rw [successor]
  apply ScopedJump.jump_entry h frame codeBase related _ continue_ rest destination todo exited
  intro fn lookup
  exact Recipe.Control.function_loop_preparations_supported h lookup

#print axioms jumps
end SClean.Split.Values.Source.ScopedJumps
