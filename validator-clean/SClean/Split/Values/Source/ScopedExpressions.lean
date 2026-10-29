/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExpressions.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprComplete
import SPromote.FrameRuntime

/-!
[inferred] The complete scoped expression induction uses the actual atomic
recipe builder and preserves every existing expression postcondition.
-- @ref LLP 0002.003#118-s4-the-route — expose a reusable scoped expression row for data and frame lowering.
-/
namespace SClean.Split.Values.Source.ScopedExpressions
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Correct (frame codeBase : Addr) (p : Program) (image : Image) : Prop :=
  ∀ a ir source ctx depth expr startByte endByte value,
    S4Homes.Recipe.ContextAt S4Homes.atomicWide p image ir ctx → S4Homes.R3.DataRel p image a ir source →
    S4Homes.Recipe.ExpressionSlice image ctx depth expr startByte endByte →
    source.machine.pc = a.imageBase+BitVec.ofNat 64 startByte →
    Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value →
    ∃ target, PublicSegments.Segment image frame codeBase source target ∧
      target.machine.pc = a.imageBase+BitVec.ofNat 64 endByte ∧ target.machine.x 0 = valueBits value ∧
      S4Homes.R3.DataRel p image a ir target ∧ S4Homes.R3.EvaluationFrame a ctx depth source target ∧
      ∀ k, k < depth → k < ctx.frame.temporaries.length →
        let address := a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[k]!)
        target.machine.mem.readLE address 8 = source.machine.mem.readLE address 8 ∧
        ∀ j, j < 8 → target.initialized (address+BitVec.ofNat 64 j) = source.initialized (address+BitVec.ofNat 64 j)

private def metadata (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program,ctx.allocation,ctx.fn,ctx.frame,ctx.types,ctx.locations⟩

private theorem metadata_wide (ctx : S4Homes.Context) (options : ctx.options = S4Homes.atomicWide) :
    S4Homes.Recipe.ExpressionProof.wideContext (metadata ctx) = ctx := by
  cases ctx
  simp only at options
  subst options
  rfl

theorem correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (S4Homes.compiler S4Homes.atomicWide).compile_with p candidate = .ok image)
    (small : p.entry.frameBytes ≤ 32768) : Correct frame codeBase p image := by
  intro a ir source ctx depth expr startByte endByte value context related slice pc evaluated
  have sharedContext : S4Homes.Recipe.ExpressionProof.ContextAt p image ir (metadata ctx) := context.2
  have sharedSlice : S4Homes.Recipe.ExpressionProof.ExpressionSlice image (metadata ctx) depth expr startByte endByte := by
    unfold S4Homes.Recipe.ExpressionProof.ExpressionSlice
    simpa only [S4Homes.Recipe.ExpressionSlice,S4Homes.Recipe.ExpressionProof.expression_transport,metadata_wide ctx context.1] using slice
  exact ScopedExpr.correct_for frame codeBase p candidate image
    (S4Homes.Recipe.static_of_compile S4Homes.atomicWide p candidate image compiled) small expr
    a ir source (metadata ctx) depth startByte endByte value sharedContext related
    (S4Homes.Recipe.ExpressionProof.Slice.of_shared image _ _ _ _ _ sharedSlice) pc evaluated

theorem inline_correct (frame codeBase : Addr) : Correct frame codeBase SInline.inlineProgram SInline.inlineRecipeImage := by
  apply correct frame codeBase SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage SInline.recipe_compiles
  rw [SInline.entry_eq,FrameRuntime.extent]
  omega

#print axioms correct
#print axioms inline_correct
end SClean.Split.Values.Source.ScopedExpressions
