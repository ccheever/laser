import S4Homes.Recipe.R4.StatementRoot
import S4Homes.R4.SyntaxFunction

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxFunction.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
open FragmentV1.Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem lowerFunction_entry_factor (ctx : Context) (hopt : ctx.options = atomicWide)
    (hf : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (ht : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (hl : ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {})
    (hr : ctx.fn.name = ctx.program.entry.function) :
    recipeFunction atomicWide ctx.program ctx.allocation ctx.fn = (do
      mark (functionLabel ctx.fn.name)
      preparationBuilder ctx
      recipeStatement ctx [] (rootExits ctx.fn.name) .endFunction ctx.fn.body
      rootEgressBuilder ctx) := by
  cases ctx with
  | mk options p allocation fn frame types locations =>
    dsimp only at hopt
    subst options
    simp only at hf ht hl hr
    subst locations
    simp only [recipeFunction, hf, requireSome, ht, fromIR, Except.mapError, lift_ok, pure_bind, atomicWide, literalWide, nozeroWide, Bool.not_true, Bool.false_eq_true, ite_false, ite_true]
    simp only [hr, beq_self_eq_true, ite_true]
    simp only [preparationBuilder, reloadParametersBuilder,
      reloadHomeBuilder, rootEgressBuilder, rootExits, bind_assoc, pure_bind, then_pure_unit]
    simp only [option_bind, bind_assoc, pure_bind, hr]
    rfl

theorem lowerFunctionState_run (p : Program) (candidate : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState) (h : recipeFunctionState atomicWide p candidate fn fresh = .ok output) :
    (recipeFunction atomicWide p candidate fn).run {fresh} = .ok ((),output) := by
  unfold recipeFunctionState at h
  cases hr : (recipeFunction atomicWide p candidate fn).run {fresh} with
  | error e => simp [hr,bind,Except.bind] at h
  | ok pair =>
    rcases pair with ⟨unit,body⟩
    cases unit
    have hb : body = output := by simpa [hr,bind,Except.bind,pure,Except.pure] using h
    subst body
    rfl

theorem prepared_function_root (ctx : Context) (hopt : ctx.options = atomicWide) (code : List Arm64.Instr) (output : BuildState)
    (hf : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame)
    (ht : staticFrame ctx.program ctx.fn = .ok ctx.types)
    (hl : ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {})
    (hr : ctx.fn.name = ctx.program.entry.function)
    (hc : ActionCode (preparationBuilder ctx) code)
    (h : recipeFunctionState atomicWide ctx.program ctx.allocation ctx.fn 0 = .ok output) :
    Extends (markedStatement ctx [] (rootExits ctx.fn.name) ctx.fn.body
      {items := code.reverse.map Item.instruction ++ [.label (functionLabel ctx.fn.name)]}) output := by
  have hrun := lowerFunctionState_run _ _ _ 0 output h
  rw [lowerFunction_entry_factor ctx hopt hf ht hl hr] at hrun
  let captured : BuildState := {items := [.label (functionLabel ctx.fn.name)]}
  let prepared : BuildState := {items := code.reverse.map Item.instruction ++ captured.items}
  change (do
    let (_,middle) ← (preparationBuilder ctx).run captured
    (do recipeStatement ctx [] (rootExits ctx.fn.name) .endFunction ctx.fn.body
        rootEgressBuilder ctx).run middle) = .ok ((),output) at hrun
  rw [hc captured] at hrun
  simp only [bind,Except.bind] at hrun
  obtain ⟨unit, body, hb, he⟩ := bind_run_success _ _ prepared output () hrun
  cases unit
  have hg := growing_rootEgress ctx
  unfold Growing at hg
  exact (statement_root_extends ctx [] (rootExits ctx.fn.name) .endFunction ctx.fn.body
    prepared body hb).trans (hg body () output he)

#print axioms lowerFunction_entry_factor
#print axioms preparation_recipe
#print axioms prepared_function_root
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
