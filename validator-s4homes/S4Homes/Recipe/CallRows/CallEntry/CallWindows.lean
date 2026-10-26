import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Prologue
import S4Homes.Recipe.CallRows.CallEntry.Builder

/-!
[inferred] Exact recipeCall-prefix windows separate spill, left-to-right setup,
linked branch and generated continuation metadata. Arity checks precede the
zip used for argument lowering.
-- @ref LLP 0002.003#34-producers — recover recipeCall substreams without a callee or recipeStatement oracle.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

theorem lift_ok (value : α) : (monadLift (.ok value : LowerM α) : Build α) = pure value := rfl

def resumption (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (callee : FunctionFrame) (destinations : List Name) (name : Name) : Build Unit := do
  let returnSite ← freshLabel
  mark returnSite
  modify fun s => {s with calls := ⟨ctx.fn.name, name, path, returnSite, continuation⟩ :: s.calls}
  spill ctx.frame true
  copies ctx callee destinations

theorem tail_arguments (ctx : Context) (callee : FunctionFrame) (params : List Param)
    (args : List CallArg) : Tail (arguments ctx callee params args) := by
  unfold arguments
  apply tail_forIn
  intro pair acc
  exact tail_bind _ _ (tail_prepareArgument _ _ _ _) (fun _ => tail_pure _)

theorem tail_copies (ctx : Context) (callee : FunctionFrame) (destinations : List Name) :
    Tail (copies ctx callee destinations) := by
  unfold copies
  repeat' first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_slot _ _ _ _
    | exact tail_writeHome _ _ _ _
    | refine tail_forIn _ _ _ (fun value acc => ?_)
    | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)

theorem tail_resumption (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (callee : FunctionFrame) (destinations : List Name) (name : Name) :
    Tail (resumption ctx path continuation callee destinations name) := by
  unfold resumption
  repeat' first
    | exact tail_emit _
    | exact tail_addCall _
    | exact tail_spill _ _
    | exact tail_copies _ _ _
    | exact tail_freshLabel
    | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)

theorem call_factor (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg)
    (fn : Function) (callee : FunctionFrame)
    (lookup : ctx.program.function name = .ok fn)
    (selected : ctx.allocation.frames.find? (·.function == name) = some callee)
    (argumentArity : fn.params.length = args.length)
    (resultArity : destinations.length = callee.results.length) :
    recipeCall ctx path continuation destinations name args = (do
      spill ctx.frame false
      arguments ctx callee fn.params args
      emit (.branch true (functionLabel name))
      resumption ctx path continuation callee destinations name) := by
  have arity : (fn.params.length != args.length || destinations.length != callee.results.length) = false := by
    simp [argumentArity, resultArity]
  unfold recipeCall arguments resumption copies
  simp only [lookup, selected, fromIR, Except.mapError, requireSome, arity,
    lift_ok, Bool.false_eq_true, ite_false, pure_bind]

theorem call_windows (whole : BuildState) (ctx : Context) (path : List Nat)
    (continuation : ControlPoint) (destinations : List Name) (name : Name) (args : List CallArg)
    (start finish : Nat) (window : Window whole (recipeCall ctx path continuation destinations name args) start finish) :
    ∃ fn callee spillEnd argumentsEnd branchEnd,
      ctx.program.function name = .ok fn ∧
      ctx.allocation.frames.find? (·.function == name) = some callee ∧
      fn.params.length = args.length ∧ destinations.length = callee.results.length ∧
      Window whole (spill ctx.frame false) start spillEnd ∧
      Window whole (arguments ctx callee fn.params args) spillEnd argumentsEnd ∧
      Window whole (emit (.branch true (functionLabel name))) argumentsEnd branchEnd ∧
      Window whole (resumption ctx path continuation callee destinations name) branchEnd finish := by
  have original := window
  obtain ⟨fresh, result, output, before, after, run, _⟩ := original
  cases result
  obtain ⟨parts⟩ := call_parts ctx path continuation destinations name args {fresh} output run
  rw [call_factor ctx path continuation destinations name args parts.fn parts.callee
    parts.lookup parts.selected parts.argumentArity parts.resultArity] at window
  have suffix : Tail (do
      arguments ctx parts.callee parts.fn.params args
      emit (.branch true (functionLabel name))
      resumption ctx path continuation parts.callee destinations name) := by
    refine tail_bind _ _ (tail_arguments _ _ _ _) (fun _ => ?_)
    exact tail_bind _ _ (tail_emit _) (fun _ => tail_resumption _ _ _ _ _ _)
  obtain ⟨_, spillEnd, spillWindow, rest⟩ := window_bind whole _ _ (tail_spill _ _)
    (fun _ => suffix) start finish window
  obtain ⟨_, argumentsEnd, argumentsWindow, rest⟩ := window_bind whole _ _ (tail_arguments _ _ _ _)
    (fun _ => tail_bind _ _ (tail_emit _) (fun _ => tail_resumption _ _ _ _ _ _)) spillEnd finish rest
  obtain ⟨_, branchEnd, branchWindow, resumeWindow⟩ := window_bind whole _ _ (tail_emit _)
    (fun _ => tail_resumption _ _ _ _ _ _) argumentsEnd finish rest
  exact ⟨parts.fn, parts.callee, spillEnd, argumentsEnd, branchEnd, parts.lookup, parts.selected,
    parts.argumentArity, parts.resultArity, spillWindow, argumentsWindow, branchWindow, resumeWindow⟩

theorem mapM_image {f : α → Except ε β} {xs : List α} {ys : List β}
    (run : xs.mapM f = .ok ys) (x : α) (member : x ∈ xs) : ∃ y ∈ ys, f x = .ok y := by
  induction xs generalizing ys with
  | nil => cases member
  | cons head rest ih =>
    cases first : f head with
    | error message => simp [List.mapM_cons, first, bind, Except.bind] at run
    | ok value =>
      cases last : rest.mapM f with
      | error message => simp [List.mapM_cons, first, last, bind, Except.bind] at run
      | ok tail =>
        have same : ys = value :: tail := by
          simpa only [List.mapM_cons, first, last, bind, Except.bind, pure, Except.pure,
            Except.ok.injEq] using run.symm
        rcases List.mem_cons.mp member with rfl | inRest
        · exact ⟨value, same ▸ List.mem_cons_self, first⟩
        · obtain ⟨y, hy, found⟩ := ih last inRest
          exact ⟨y, same ▸ List.mem_cons_of_mem _ hy, found⟩

theorem continuation_matches (tasks : List Task) :
    ((tasks.map ControlContext.point).headD .endFunction).matches tasks := by
  cases tasks with
  | nil => simp [ControlPoint.matches]
  | cons task rest => cases task <;> simp [ControlContext.point, ControlPoint.matches]

#print axioms call_windows
#print axioms mapM_image
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
