import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Tail

/-!
[inferred] Invert the actual recipeCall builder before reasoning about its words.
Keeping the argument loop and return continuation separate prevents a truncated
zip or a guessed return label from entering the recipeCall-entry proof.
-- @ref LLP 0002.003#34-producers — retain exact successful recipeCall-recipe sub-builders.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

def arguments (ctx : Context) (callee : FunctionFrame) (params : List Param)
    (args : List CallArg) : Build PUnit :=
  forIn (params.zip args) PUnit.unit fun (param, arg) _ => do
    recipePrepareArgument ctx callee param arg
    pure (.yield PUnit.unit)

def copies (ctx : Context) (callee : FunctionFrame) (destinations : List Name) : Build Unit := do
  for (name, offset) in destinations.zip callee.results do
    slot true 0 callee offset
    writeHome ctx.options ctx.frame (← contextHome ctx name) 0

structure CallParts (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg)
    (input output : BuildState) where
  fn : Function
  callee : FunctionFrame
  lookup : ctx.program.function name = .ok fn
  selected : ctx.allocation.frames.find? (·.function == name) = some callee
  argumentArity : fn.params.length = args.length
  resultArity : destinations.length = callee.results.length
  spilled : BuildState
  prepared : BuildState
  returnSite : Label
  spillRun : (spill ctx.frame false).run input = .ok ((), spilled)
  argumentsRun : (arguments ctx callee fn.params args).run spilled = .ok (PUnit.unit, prepared)
  returnSiteEq : returnSite = "L" ++ toString prepared.fresh
  resumeRun : (do
    spill ctx.frame true
    copies ctx callee destinations).run
      { prepared with
        items := .label returnSite :: .branch true (functionLabel name) :: prepared.items
        calls := ⟨ctx.fn.name, name, path, returnSite, continuation⟩ :: prepared.calls
        fresh := prepared.fresh + 1 } = .ok ((), output)

theorem call_parts (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg)
    (input output : BuildState)
    (run : (recipeCall ctx path continuation destinations name args).run input = .ok ((), output)) :
    Nonempty (CallParts ctx path continuation destinations name args input output) := by
  unfold recipeCall at run
  obtain ⟨fn, lookup, run⟩ := run_lift_ok _ _ _ _ run
  obtain ⟨callee, selected, run⟩ := run_lift_ok _ _ _ _ run
  have lookup : ctx.program.function name = .ok fn := by
    cases h : ctx.program.function name with
    | error message => simp [fromIR, h, Except.mapError] at lookup
    | ok actual => simpa only [fromIR, h, Except.mapError, Except.ok.injEq] using lookup
  have selected : ctx.allocation.frames.find? (·.function == name) = some callee := by
    cases h : ctx.allocation.frames.find? (·.function == name) with
    | none => simp [requireSome, h] at selected
    | some actual =>
      have same : actual = callee := by simpa only [requireSome, h, Except.ok.injEq] using selected
      exact congrArg some same
  split at run
  · obtain ⟨_, _, impossible, _⟩ := run_bind_ok run
    cases impossible
  · rename_i arity
    have arity := Bool.or_eq_false_iff.mp (Bool.eq_false_iff.mpr arity)
    have argumentsArity : fn.params.length = args.length := by simpa using arity.1
    have resultsArity : destinations.length = callee.results.length := by simpa using arity.2
    obtain ⟨spillUnit, spilled, spillRun, run⟩ := run_bind_ok run
    cases spillUnit
    obtain ⟨argumentUnit, prepared, argumentsRun, run⟩ := run_bind_ok run
    cases argumentUnit
    refine ⟨⟨fn, callee, lookup, selected, argumentsArity, resultsArity,
      spilled, prepared, "L" ++ toString prepared.fresh, spillRun, argumentsRun, rfl, ?_⟩⟩
    exact run

#print axioms call_parts
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
