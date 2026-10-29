/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedStructural.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedEntries
import S4Homes.Recipe.Control.Entries
import Validator.Lower.FragmentV1.Erasure
import Validator.Lower.FragmentV1.LoopSource
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource
import S4Homes.R3.Structural
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[inferred] Structural source transitions retain public scope through the
strengthened entry helpers. No expression or data operation is assumed.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace SClean.Split.Values.Source.ScopedStructural
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open FragmentV1Alloc
open S4Homes
open Encode (Item Label)
open R3
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Showcase.FragmentV1

theorem structural_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static atomicWide p candidate image) (homes : HomeLaws) :
    ∀ (a : EntryInput) ir next s, S4Homes.StateRel p image a ir s →
      R3.StructuralCase ir → step p ir = .next next → ∀ frame codeBase,
      ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.StateRel p image a next t := by
  intro a ir next s related selected sourceStep frame codeBase
  cases selected with
  | seq first second rest todo =>
    have same : {ir with todo := .stmt (.seq first second)::rest} = ir := by
      cases ir; simp_all
    have source := Erased.seq_step p ir rest first second
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact ScopedEntries.seq_entry h frame codeBase related first second rest todo
  | ite prep condition yes no rest todo =>
    have same : {ir with todo := .stmt (.ite prep condition yes no)::rest} = ir := by
      cases ir; simp_all
    have source := Erased.ite_step p ir rest prep condition yes no
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact ScopedEntries.ite_entry h frame codeBase related prep yes no condition rest todo
  | «while» prep condition ann body rest todo =>
    have same : {ir with todo := .stmt (.while prep condition ann body)::rest} = ir := by
      cases ir; simp_all
    have source := Erased.while_step p ir rest prep condition ann body
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact ScopedEntries.while_entry h frame codeBase related prep body condition ann rest todo
  | loopHead prep condition ann body previous rest todo =>
    have same : {ir with todo := .loopHead prep condition ann body previous::rest} = ir := by
      cases ir; simp_all
    obtain ⟨_, target⟩ := Simulation.Statements.loop_head_source p ir next rest prep body
      condition ann previous (by simpa only [same] using sourceStep)
    rw [target]
    exact ScopedEntries.loop_head_entry h frame codeBase related prep body condition ann previous rest todo
  | loopNext prep condition ann body rank rest todo =>
    have same : {ir with todo := .loopNext prep condition ann body rank::rest} = ir := by
      cases ir; simp_all
    have source := Statement.loop_next_step p {ir with todo := rest} prep body condition ann rank
    change step p {ir with todo := .loopNext prep condition ann body rank::rest} = _ at source
    rw [same] at source
    rw [Transition.next.inj (sourceStep.symm.trans source)]
    exact ScopedEntries.loop_next_entry h frame codeBase related prep body condition ann rank rest todo

#print axioms structural_steps
end SClean.Split.Values.Source.ScopedStructural
