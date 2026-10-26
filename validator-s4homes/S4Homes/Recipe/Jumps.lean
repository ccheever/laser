import S4Homes.Recipe.Control.JumpExecution
import S4Homes.Recipe.Control.PreparationSupport
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource
import S4Homes.R3.Jumps
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Showcase.FragmentV1

theorem jump_steps_supported (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    R3.CaseSteps p image (R3.SupportedJumpCase p) := by
  intro a ir next s related _ selected stepped _
  obtain ⟨⟨statement, rest, selected, todo⟩, supported⟩ := selected
  have choice : ∃ continue_ : Bool, statement = if continue_ then .continueLoop else .breakLoop := by
    cases selected
    · exact ⟨false, rfl⟩
    · exact ⟨true, rfl⟩
  obtain ⟨continue_, rfl⟩ := choice
  obtain ⟨destination, exited, successor⟩ := Simulation.Statements.exit_source p ir next rest continue_
    (by simpa only [← todo] using stepped)
  rw [successor]
  exact Control.jump_entry h related supported continue_ rest destination todo exited

/-- The configured compiler rejects every function selected by this case. -/
theorem jump_steps_escaping_preparation (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    R3.CaseSteps p image (R3.EscapingPreparationJumpCase p) := by
  intro a ir next s related _ selected stepped safe
  obtain ⟨_, fn, lookup, unsupported⟩ := selected
  have supported := Control.function_loop_preparations_supported h lookup
  simp only [unsupported, Bool.false_eq_true] at supported

theorem jump_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    R3.JumpSteps p image := by
  exact R3.jump_steps_of_cases p image (jump_steps_supported p candidate image h homes)
    (jump_steps_escaping_preparation p candidate image h homes)

#print axioms jump_steps_supported
#print axioms jump_steps_escaping_preparation
#print axioms jump_steps
end Validator.Lower.FragmentV1.S4Homes.Recipe
