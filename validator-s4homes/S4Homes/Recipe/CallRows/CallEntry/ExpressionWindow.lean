import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.ExpressionScope

/-!
[observed] An recipeExpression's generated branch labels are local to its own
window. Resetting the label collector preserves the resolved instructions
using the same image pool offsets.
This is a syntax lemma, not ExpressionCorrect or an execution assumption.
-- @ref LLP 0002.003#118-s4-the-route — expose exact recipeExpression-window extraction separately from argument execution.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc

theorem expression_window_slice (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (ctx : S4Homes.Context)
    (context : ContextAt p image ir ctx)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (depth : Nat) (expr : Expr) (start finish : Nat)
    (window : Window whole (S4Homes.recipeExpression ctx depth expr) start finish) :
    CallRows.ExpressionSlice image ctx depth expr start finish := by
  have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved
    _ start finish window
  have wf := gatherLabels_wf whole.items 0 {} labels bytes .empty gathered
  apply closed_slice image labels all (S4Homes.recipeExpression ctx depth expr) start finish wf slice
  intro fresh output run
  have refs := expression_refs_local ctx depth expr fresh output run
  have names : image.poolOffsets.map (·.name) = p.constants.map (·.name) := static.placement.1.2.2.2.2.2.1
  simpa only [names, context.2.1] using refs

#print axioms expression_window_slice
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
