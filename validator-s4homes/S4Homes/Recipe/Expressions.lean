import S4Homes.Recipe.ExpressionProof.Complete

/-!
[observed] The nozeroWide expression induction is transported through the
option-erased metadata view and the actual atomic recipe emitter. Binary
operand preparation reuses the closed E-home, E-literal and E-length facts.
-- @ref LLP 0002.003#118-s4-the-route — discharge the atomic expression row without changing StateRel.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1
set_option Elab.async false

private def expressionMetadata (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

private theorem atomic_metadata (ctx : S4Homes.Context) (options : ctx.options = atomicWide) :
    ExpressionProof.wideContext (expressionMetadata ctx) = ctx := by
  cases ctx
  simp only at options
  subst options
  rfl

theorem expression_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static atomicWide p candidate image) (_homes : HomeLaws) :
    ExpressionCorrect atomicWide p image := by
  intro a ir s ctx depth expr startByte endByte value hc hd hs hpc heval
  have context : ExpressionProof.ContextAt p image ir (expressionMetadata ctx) := hc.2
  have slice : ExpressionProof.ExpressionSlice image (expressionMetadata ctx)
      depth expr startByte endByte := by
    unfold ExpressionProof.ExpressionSlice
    simpa only [ExpressionSlice, ExpressionProof.expression_transport, atomic_metadata ctx hc.1] using hs
  exact ExpressionProof.correct_for p candidate image h expr a ir s (expressionMetadata ctx)
    depth startByte endByte value context hd
    (ExpressionProof.Slice.of_shared image _ _ _ _ _ slice) hpc heval

theorem expression_correct_of_compile (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    ExpressionCorrect atomicWide p image :=
  expression_correct p candidate image (static_of_compile atomicWide p candidate image compiled) home_laws

#print axioms expression_correct
#print axioms expression_correct_of_compile
end Validator.Lower.FragmentV1.S4Homes.Recipe
