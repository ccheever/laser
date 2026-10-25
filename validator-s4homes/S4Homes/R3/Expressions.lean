import S4Homes.R3.ExpressionProof.Complete

/-!
[observed] The recursive proof is S3's expression simulation transported to
actual allocator builder states and wide canonical home reads.
[inferred] The context adapter forgets only the fixed lowering options; all
runtime fields, including suspended register spills, are retained.
-- @ref LLP 0002.003#118-s4-the-route — close the configured expression row without unconditional HomeStorage.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1
set_option Elab.async false

private def expressionMetadata (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

private theorem wide_metadata (ctx : S4Homes.Context) (options : ctx.options = nozeroWide) :
    ExpressionProof.wideContext (expressionMetadata ctx) = ctx := by
  cases ctx
  simp only at options
  subst options
  rfl

theorem expression_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (_homes : HomeLaws) :
    ExpressionCorrect p image := by
  intro a ir s ctx depth expr startByte endByte value hc hd hs hpc heval
  have context : ExpressionProof.ContextAt p image ir (expressionMetadata ctx) := hc.2
  have slice : ExpressionProof.ExpressionSlice image (expressionMetadata ctx)
      depth expr startByte endByte := by
    unfold ExpressionProof.ExpressionSlice
    simpa only [ExpressionSlice, ExpressionProof.expression_transport, wide_metadata ctx hc.1] using hs
  exact ExpressionProof.correct_for p candidate image h expr a ir s (expressionMetadata ctx)
    depth startByte endByte value context hd
    (ExpressionProof.Slice.of_shared image _ _ _ _ _ slice) hpc heval

#print axioms expression_correct
end Validator.Lower.FragmentV1.S4Homes.R3
