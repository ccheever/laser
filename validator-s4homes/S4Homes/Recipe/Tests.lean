import S4Homes.Recipe.TestSupport.Branch
import S4Homes.Recipe.TestSupport.LoopBody
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource
import S4Homes.R3.Tests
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

theorem test_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) (expressions : Recipe.ExpressionCorrect atomicWide p image) :
    R3.TestSteps p image := by
  intro a ir next s related _ test sourceStep _
  cases test with
  | branch condition yes no rest todo =>
    have same : {ir with todo := .branch condition yes no :: rest} = ir := by
      simp only [← todo]
    obtain ⟨value, evaluated, target⟩ := Simulation.Statements.branch_source
      p ir next rest condition yes no (by simpa only [same] using sourceStep)
    rw [target]
    exact TestSupport.branch_entry h expressions related condition yes no rest todo value evaluated
  | loopTrue prep condition ann body previous rest todo evaluated =>
    have same : {ir with todo := .loopTest prep condition ann body previous :: rest} = ir := by
      simp only [← todo]
    rcases Simulation.Statements.loop_test_source p ir next rest prep body condition ann previous
        (by simpa only [same] using sourceStep) with falseCase | trueCase
    · have impossible := falseCase.1.symm.trans evaluated
      cases impossible
    · obtain ⟨_, rank, target⟩ := trueCase
      rw [target]
      exact TestSupport.loop_body_entry h expressions related prep body condition ann previous rank rest todo evaluated

#print axioms test_steps

end Validator.Lower.FragmentV1.S4Homes.Recipe
