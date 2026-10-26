import S4Homes.Recipe.R4.ReturnRecipe
import S4Homes.R4.SyntaxEgress

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxEgress.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
open Simulation.Boundary (egress threeOffsets)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem root_function_egress (ctx : S4Homes.Context) (r0 r1 r2 : Nat) (results : ctx.frame.results = [r0,r1,r2])
    (hopt : ctx.options = atomicWide)
    (hf : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (ht : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (hl : ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {})
    (hr : ctx.fn.name = ctx.program.entry.function) (head : BuildState)
    (h : recipeFunctionState atomicWide ctx.program ctx.allocation ctx.fn 0 = .ok head) :
    ∃ before, head.items.reverse = before ++ .label (returnLabel ctx.fn.name) ::
      (egress (threeOffsets (ctx.frame.offset+r0) (ctx.frame.offset+r1) (ctx.frame.offset+r2))
        (ctx.frame.offset+ctx.frame.savedLink)).map Item.instruction := by
  have run := lowerFunctionState_run _ _ _ 0 head h
  rw [lowerFunction_entry_factor ctx hopt hf ht hl hr] at run
  obtain ⟨_,s1,_,run⟩ := bind_run_success _ _ {fresh := 0} head () run
  obtain ⟨_,s2,_,run⟩ := bind_run_success _ _ s1 head () run
  obtain ⟨_,s3,_,run⟩ := bind_run_success _ _ s2 head () run
  exact ⟨s3.items.reverse,rootEgress_items ctx r0 r1 r2 results s3 head run⟩

#print axioms rootTail_recipe
#print axioms root_function_egress
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
