import S4Homes.Recipe.Transport
import S4Homes.Recipe.Functions
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.CompilerFacts
import S4Homes.R3.HomeRead
import S4Homes.R3.ResolverTransport

/-!
[observed] These are the recipe split's exact contracts, specialized to
atomicWide; the source relation and machine protocol remain R3's proved ones.
[inferred] Lane-local aliases keep the mechanical syntax ports independent
of assembly edits by concurrent lanes.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved call and resumption protocols.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
open Showcase.FragmentV1
set_option Elab.async false

abbrev Static := Recipe.Static atomicWide
abbrev ContextAt := Recipe.ContextAt atomicWide
abbrev ExpressionCorrect := Recipe.ExpressionCorrect atomicWide
abbrev ExpressionSlice := Recipe.ExpressionSlice

-- The option-erasure lemmas are the only home-recipe transport required.
theorem readHome_recipe (layout : FunctionFrame) (home : Home) :
    R3.ActionCode (readHome atomicWide layout home 0) (R3.readHomeCode layout home) := by
  rw [readHome_options atomicWide rfl]
  exact R3.readHome_recipe layout home

theorem writeHome_recipe (layout : FunctionFrame) (home : Home) :
    R3.ActionCode (writeHome atomicWide layout home 0) (R3.writeHomeCode layout home) := by
  rw [writeHome_options atomicWide rfl]
  exact R3.writeHome_recipe layout home

#print axioms readHome_recipe
#print axioms writeHome_recipe
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
