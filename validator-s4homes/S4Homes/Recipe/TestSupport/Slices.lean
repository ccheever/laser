import S4Homes.Recipe.TestSupport.Build
import S4Homes.R3.TestSupport.Labels
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.Slices
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
theorem expressionSlice_of_stream (image : Image) (ctx : Context) (depth : Nat) (expr : Expr)
    (fresh : Nat) (output : BuildState) (before after : List Item) (labels all : Labels)
    (finish : Nat)
    (he : (recipeExpression ctx depth expr).run {fresh} = .ok ((), output))
    (hg : gatherLabels (before ++ output.items.reverse ++ after) 0 {} = .ok (labels, finish))
    (hp : withPools labels image.poolOffsets = .ok all)
    (hr : resolveItems labels all (before ++ output.items.reverse ++ after) 0 = .ok image.intentions)
    (hc : R3.TestSupport.LocalBranches output.items.reverse)
    (ha : R3.TestSupport.PoolReferences output.items.reverse image.poolOffsets)
    (hwords : image.codeWords = image.intentions.length) :
    ExpressionSlice image ctx depth expr (itemBytes before)
      (itemBytes before + itemBytes output.items.reverse) := by
  have wholeWF := (R3.TestSupport.gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty hg).1
  have gather : gatherLabels (before ++ (output.items.reverse ++ after)) 0 {} =
      .ok (labels, finish) := by simpa only [List.append_assoc] using hg
  obtain ⟨priorLabels, start, hprior, hrest⟩ := R3.TestSupport.gatherLabels_split gather
  have prior := R3.TestSupport.gatherLabels_properties before 0 {} priorLabels start Std.TreeMap.Raw.WF.empty hprior
  have startEq : start = itemBytes before := by simpa only [Nat.zero_add] using prior.2.1
  obtain ⟨sliceLabels, ending, hslice, hlater⟩ := R3.TestSupport.gatherLabels_split hrest
  have slice := R3.TestSupport.gatherLabels_properties output.items.reverse start priorLabels sliceLabels ending prior.1 hslice
  have later := R3.TestSupport.gatherLabels_properties after ending sliceLabels labels finish slice.1 hlater
  obtain ⟨localLabels, hlocal, localWF, localExt⟩ := R3.TestSupport.gatherLabels_local prior.1 hslice
  have localGlobal : R3.TestSupport.LabelsExtend localLabels labels := R3.TestSupport.labelsExtend_trans localExt later.2.2
  obtain ⟨localAll, hlocalPools, _, _⟩ := R3.TestSupport.withPools_weaken image.poolOffsets localLabels labels all
    localWF wholeWF localGlobal hp
  have localPoolFacts := R3.TestSupport.withPools_properties image.poolOffsets localLabels localAll localWF hlocalPools
  have globalPoolFacts := R3.TestSupport.withPools_properties image.poolOffsets labels all wholeWF hp
  have resolution : resolveItems localLabels localAll output.items.reverse start =
      resolveItems labels all output.items.reverse start := by
    apply R3.TestSupport.resolveItems_congr
    · intro item hm target ht
      obtain ⟨offset, hv⟩ := R3.TestSupport.markedLabel_some Std.TreeMap.Raw.WF.empty hlocal (hc item hm target ht)
      rw [hv, localGlobal target offset hv]
    · intro item hm target ht
      obtain ⟨pool, hm, hname⟩ := ha item hm target ht
      subst target
      rw [localPoolFacts.2.2 pool hm, globalPoolFacts.2.2 pool hm]
  have resolved : resolveItems labels all (before ++ (output.items.reverse ++ after)) 0 =
      .ok image.intentions := by simpa only [List.append_assoc] using hr
  obtain ⟨first, rest, hfirst, hrest, hfull⟩ := R3.TestSupport.resolveItems_split resolved
  obtain ⟨middle, last, hmiddle, hlast, hparts⟩ := R3.TestSupport.resolveItems_split hrest
  have firstLength := R3.TestSupport.resolveItems_length before 0 labels all first hfirst
  have middleLength := R3.TestSupport.resolveItems_length output.items.reverse start labels all middle
    (by simpa only [Nat.zero_add, startEq] using hmiddle)
  have hlocalResolution : resolveItems localLabels localAll output.items.reverse (itemBytes before) = .ok middle := by
    rw [← startEq, resolution]
    simpa only [Nat.zero_add, startEq] using hmiddle
  have instructionsEq : image.intentions = first ++ (middle ++ last) := by rw [hfull, hparts]
  refine ⟨fresh, output, localLabels, localAll, middle, he, ?_, hlocalPools,
    hlocalResolution, ?_, ?_, ?_⟩
  · simpa only [startEq, slice.2.1] using hlocal
  · rw [firstLength]
    omega
  · rw [firstLength, hwords, instructionsEq, List.length_append, List.length_append]
    omega
  · rw [instructionsEq, firstLength]
    simp only [Nat.mul_div_cancel_left _ (by decide : 0 < 4), List.drop_left, List.take_left]

#print axioms expressionSlice_of_stream
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
