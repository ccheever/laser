import S4Homes.R3.Data.Resolver
import S4Homes.R3.Data.ExpressionTrace

/-!
[observed] S3's local/global resolver proof is independent of the expression
builder. Reuse its label lemmas on mapped items, then attach the actual S4 run.
-- @ref LLP 0002.003#34-producers — prove exact configured slices without a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.DataResolution
open Showcase.FragmentV1 Certificate Simulation.Statements
set_option backward.isDefEq.respectTransparency false

theorem resolved_substream (image : Image) (items before after : List Item) (labels all : Labels)
    (finish : Nat)
    (hg : gatherLabels (before ++ items ++ after) 0 {} = .ok (labels, finish))
    (hp : withPools labels image.poolOffsets = .ok all)
    (hr : resolveItems labels all (before ++ items ++ after) 0 = .ok image.intentions)
    (hc : LocalBranches items) (ha : PoolReferences items image.poolOffsets)
    (hwords : image.codeWords = image.intentions.length) :
    ∃ localLabels localAll instructions,
      gatherLabels items (itemBytes before) {} = .ok (localLabels, itemBytes before+itemBytes items) ∧
      withPools localLabels image.poolOffsets = .ok localAll ∧
      resolveItems localLabels localAll items (itemBytes before) = .ok instructions ∧
      itemBytes before % 4 = 0 ∧ itemBytes before+4*instructions.length ≤ 4*image.codeWords ∧
      (image.intentions.drop (itemBytes before/4)).take instructions.length = instructions := by
  have wholeWF := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty hg).1
  have gather : gatherLabels (before ++ (items ++ after)) 0 {} =
      .ok (labels, finish) := by simpa only [List.append_assoc] using hg
  obtain ⟨priorLabels, start, hprior, hrest⟩ := gatherLabels_split gather
  have prior := gatherLabels_properties before 0 {} priorLabels start Std.TreeMap.Raw.WF.empty hprior
  have startEq : start = itemBytes before := by simpa only [Nat.zero_add] using prior.2.1
  obtain ⟨sliceLabels, ending, hslice, hlater⟩ := gatherLabels_split hrest
  have slice := gatherLabels_properties items start priorLabels sliceLabels ending prior.1 hslice
  have later := gatherLabels_properties after ending sliceLabels labels finish slice.1 hlater
  obtain ⟨localLabels, hlocal, localWF, localExt⟩ := gatherLabels_local prior.1 hslice
  have localGlobal : LabelsExtend localLabels labels := labelsExtend_trans localExt later.2.2
  obtain ⟨localAll, hlocalPools, _, _⟩ := withPools_weaken image.poolOffsets localLabels labels all
    localWF wholeWF localGlobal hp
  have localPoolFacts := withPools_properties image.poolOffsets localLabels localAll localWF hlocalPools
  have globalPoolFacts := withPools_properties image.poolOffsets labels all wholeWF hp
  have resolution : resolveItems localLabels localAll items start =
      resolveItems labels all items start := by
    apply resolveItems_congr
    · intro item hm target ht
      obtain ⟨offset, hv⟩ := markedLabel_some Std.TreeMap.Raw.WF.empty hlocal (hc item hm target ht)
      rw [hv, localGlobal target offset hv]
    · intro item hm target ht
      obtain ⟨pool, hm, hname⟩ := ha item hm target ht
      subst target
      rw [localPoolFacts.2.2 pool hm, globalPoolFacts.2.2 pool hm]
  have resolved : resolveItems labels all (before ++ (items ++ after)) 0 =
      .ok image.intentions := by simpa only [List.append_assoc] using hr
  obtain ⟨first, rest, hfirst, hrest, hfull⟩ := resolveItems_split resolved
  obtain ⟨middle, last, hmiddle, hlast, hparts⟩ := resolveItems_split hrest
  have firstLength := resolveItems_length before 0 labels all first hfirst
  have middleLength := resolveItems_length items start labels all middle
    (by simpa only [Nat.zero_add, startEq] using hmiddle)
  have hlocalResolution : resolveItems localLabels localAll items (itemBytes before) = .ok middle := by
    rw [← startEq, resolution]
    simpa only [Nat.zero_add, startEq] using hmiddle
  have instructionsEq : image.intentions = first ++ (middle ++ last) := by rw [hfull, hparts]
  refine ⟨localLabels, localAll, middle, ?_, hlocalPools,
    hlocalResolution, ?_, ?_, ?_⟩
  · simpa only [startEq, slice.2.1] using hlocal
  · rw [firstLength]
    omega
  · rw [firstLength, hwords, instructionsEq, List.length_append, List.length_append]
    omega
  · rw [instructionsEq, firstLength]
    simp only [Nat.mul_div_cancel_left _ (by decide : 0 < 4), List.drop_left, List.take_left]

end Validator.Lower.FragmentV1.S4Homes.R3.DataResolution

namespace Validator.Lower.FragmentV1.S4Homes.R3.Data
open Showcase.FragmentV1 FragmentV1Alloc
set_option backward.isDefEq.respectTransparency false

theorem expressionSlice_of_certificate {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (stream : Stream image) (ctx : Context) (depth : Nat)
    (expr : Expr) (fresh : Nat) (output : BuildState) (before after : List Encode.Item)
    (he : (expression ctx depth expr).run {fresh} = .ok ((), output))
    (hs : stream.symbolic.items = before ++ output.items.reverse ++ after)
    (names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name)) :
    ExpressionSlice image ctx depth expr (itemBytes before)
      (itemBytes before + itemBytes output.items.reverse) := by
  have refs := expression_references ctx depth expr image.poolOffsets names he
  have branches : Simulation.Statements.LocalBranches (output.items.reverse.map toS3Item) := by
    intro item member target reference
    obtain ⟨actual, actualMember, rfl⟩ := List.mem_map.mp member
    have reference' : CodeRef actual target := by
      cases actual <;> simpa only [toS3Item, CodeRef, Simulation.Statements.CodeRef] using reference
    exact List.mem_map.mpr ⟨.label target, refs.1 actual actualMember target reference', rfl⟩
  have pools : Simulation.Statements.PoolReferences (output.items.reverse.map toS3Item) image.poolOffsets := by
    intro item member target reference
    obtain ⟨actual, actualMember, rfl⟩ := List.mem_map.mp member
    have reference' : PoolRef actual target := by
      cases actual <;> simpa only [toS3Item, PoolRef, Simulation.Statements.PoolRef] using reference
    exact refs.2 actual actualMember target reference'
  obtain ⟨labels, all, instructions, gathered, pooled, resolved, aligned, bounded, slice⟩ :=
    DataResolution.resolved_substream image (output.items.reverse.map toS3Item)
      (before.map toS3Item) (after.map toS3Item) stream.labels stream.allLabels stream.endByte
      (by simpa only [gatherLabels_transport, ← List.map_append, ← hs] using stream.gathered)
      stream.pools
      (by simpa only [resolveItems_transport, ← List.map_append, ← hs] using stream.instructions)
      branches pools h.placement.2.1
  refine ⟨fresh, output, labels, all, instructions, he, ?_, pooled, ?_, ?_, ?_, ?_⟩
  · simpa only [gatherLabels_transport, itemBytes_transport] using gathered
  · simpa only [resolveItems_transport, itemBytes_transport] using resolved
  · simpa only [itemBytes_transport] using aligned
  · simpa only [itemBytes_transport] using bounded
  · simpa only [itemBytes_transport] using slice

#print axioms expressionSlice_of_certificate


end Validator.Lower.FragmentV1.S4Homes.R3.Data
