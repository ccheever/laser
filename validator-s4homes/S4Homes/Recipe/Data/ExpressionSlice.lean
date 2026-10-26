import S4Homes.R3.Data.ExpressionSlice
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Resolver
import S4Homes.Recipe.Data.ExpressionTrace

/-!
[observed] Syntax port of `S4Homes/R3/Data/ExpressionSlice.lean` to the atomic recipe builder.

[observed] S3's local/global resolver proof is independent of the recipeExpression
builder. Reuse its label lemmas on mapped items, then attach the actual S4 run.
-- @ref LLP 0002.003#34-producers — prove exact configured slices without a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.DataResolution
open Showcase.FragmentV1 Certificate Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

export R3.DataResolution (resolved_substream)

end Validator.Lower.FragmentV1.S4Homes.Recipe.DataResolution

namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem expressionSlice_of_certificate {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) (stream : Stream image) (ctx : Context) (depth : Nat)
    (expr : Expr) (fresh : Nat) (output : BuildState) (before after : List Encode.Item)
    (he : (recipeExpression ctx depth expr).run {fresh} = .ok ((), output))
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


end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
