import S4Homes.Recipe.TestSupport.Extraction
import S4Homes.Recipe.TestSupport.Context
import S4Homes.Recipe.TestSupport.Certificate
import S4Homes.R3.TestSupport.StatementExtraction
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
open Simulation.Statements (bind_ok StmtAt NodeKey statementKeys functionKeys resolvedKey function_lookup)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements (bind_ok StmtAt NodeKey statementKeys functionKeys resolvedKey function_lookup)

theorem statement_of_occurs {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) {ir : Config} {fn : Function}
    (lookup : p.function ir.frame.function = .ok fn) {route : List Nat} {part : Stmt}
    (atPath : StmtAt route part fn.body) :
    ∃ stream : R3.TestSupport.Stream image, ∃ ctx exits continuation fresh isolated before after,
      Recipe.ContextAt atomicWide p image ir ctx ∧
      (recipeStatement ctx route exits continuation part).run {fresh} = .ok ((), isolated) ∧
      stream.symbolic.items = before ++ isolated.items.reverse ++ after ∧
      ∀ node ∈ isolated.nodes, node ∈ stream.symbolic.nodes := by
  obtain ⟨stream, hs⟩ := static_stream h
  obtain ⟨fresh, output, before, after, lowered, hi, included, _⟩ := recipeProgram_member hs lookup
  obtain ⟨ctx, hctx, hframe⟩ := lowerFunction_context lookup lowered
  have fnEq : ctx.fn = fn := Except.ok.inj (hctx.2.2.2.1.symm.trans lookup)
  have frame : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [hctx.2.2.1, fnEq] using hframe
  have body := lowerFunction_contains_body ctx frame
    (by simpa only [hctx.2.1] using hctx.2.2.2.2.2.2.2.1) hctx.2.2.2.2.2.2.2.2
  have selected := statement_contains_substatement (whole := ctx.fn.body)
    (by simpa only [fnEq] using atPath) ctx []
    ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩ .endFunction
  have contained := containsStatement_trans selected body
  have run : (recipeFunction ctx.options ctx.program ctx.allocation ctx.fn).run {fresh} = .ok ((), output) := by
    simpa only [hctx.1, hctx.2.1, hctx.2.2.1, fnEq] using function_run lowered
  obtain ⟨exits, continuation, partFresh, isolated, partBefore, partAfter, hp, hitems, hnodes⟩ :=
    contained {fresh} () output run
  refine ⟨stream, ctx, exits, continuation, partFresh, isolated, before++partBefore,
    partAfter++after, hctx, ?_, ?_, ?_⟩
  · simpa only [List.nil_append] using hp
  · simp only [hi, hitems, List.append_assoc]
  · intro node member
    exact included node (hnodes node member)

#print axioms statement_of_occurs
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
