import S4Homes.Recipe.Control.Entries
import Validator.Lower.FragmentV1.Erasure
import Validator.Lower.FragmentV1.LoopSource
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource
import S4Homes.R3.Structural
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

theorem structural_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    R3.StructuralSteps p image := by
  intro a ir next s related _ selected sourceStep _
  cases selected with
  | seq first second rest todo =>
    have same : {ir with todo := .stmt (.seq first second)::rest} = ir := by
      cases ir; simp_all
    have source := Erased.seq_step p ir rest first second
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact Control.seq_entry h related first second rest todo
  | ite prep condition yes no rest todo =>
    have same : {ir with todo := .stmt (.ite prep condition yes no)::rest} = ir := by
      cases ir; simp_all
    have source := Erased.ite_step p ir rest prep condition yes no
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact Control.ite_entry h related prep yes no condition rest todo
  | «while» prep condition ann body rest todo =>
    have same : {ir with todo := .stmt (.while prep condition ann body)::rest} = ir := by
      cases ir; simp_all
    have source := Erased.while_step p ir rest prep condition ann body
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact Control.while_entry h related prep body condition ann rest todo
  | loopHead prep condition ann body previous rest todo =>
    have same : {ir with todo := .loopHead prep condition ann body previous::rest} = ir := by
      cases ir; simp_all
    obtain ⟨_, target⟩ := Simulation.Statements.loop_head_source p ir next rest prep body
      condition ann previous (by simpa only [same] using sourceStep)
    rw [target]
    exact Control.loop_head_entry h related prep body condition ann previous rest todo
  | loopNext prep condition ann body rank rest todo =>
    have same : {ir with todo := .loopNext prep condition ann body rank::rest} = ir := by
      cases ir; simp_all
    have source := Statement.loop_next_step p {ir with todo := rest} prep body condition ann rank
    change step p {ir with todo := .loopNext prep condition ann body rank::rest} = _ at source
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact Control.loop_next_entry h related prep body condition ann rank rest todo

#print axioms structural_steps
end Validator.Lower.FragmentV1.S4Homes.Recipe
