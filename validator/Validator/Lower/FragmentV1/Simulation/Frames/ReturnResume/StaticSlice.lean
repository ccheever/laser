import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.CallExtraction
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.Recipe

/-!
[inferred] Lift a suspended source call's recipe to a contiguous slice of
the certified image, retaining the generated call boundary at its first byte.
-- @ref LLP 0002.003#34-producers — resolve the actual reload/copy stream and its return-site metadata together.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

theorem resume_itemBytes_append (xs ys : List Item) : itemBytes (xs ++ ys) = itemBytes xs + itemBytes ys := by
  induction xs with
  | nil => simp [itemBytes]
  | cons x xs ih => cases x <;> simp only [List.cons_append, itemBytes, ih] <;> omega

theorem mapM_mem_of_run (f : α → Except ε β) (xs : List α) (ys : List β)
    (run : xs.mapM f = .ok ys) (x : α) (member : x ∈ xs) (y : β) (value : f x = .ok y) : y ∈ ys := by
  induction xs generalizing ys with
  | nil => cases member
  | cons head xs ih =>
    cases first : f head with
    | error message => simp [List.mapM_cons, first, bind, Except.bind] at run
    | ok result =>
      cases last : xs.mapM f with
      | error message => simp [List.mapM_cons, first, last, bind, Except.bind] at run
      | ok rest =>
        have same : ys = result :: rest := by
          simpa [List.mapM_cons, first, last, bind, Except.bind, pure, Except.pure] using run.symm
        rw [same]
        rcases List.mem_cons.mp member with rfl | tail
        · exact List.mem_cons.mpr (Or.inl (Except.ok.inj (value.symm.trans first)))
        · exact List.mem_cons_of_mem _ (ih rest last tail)

theorem static_call_resume_slice (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn)
    (destinations : List Name) (name : Name) (args : List CallArg) (location : Site)
    (call : source.source = .statement (.call destinations name args location)) :
    ∃ ctx callee before after,
      ContextAt p image ir ctx ∧
      callee ∈ image.allocation.frames ∧ callee.function = name ∧
      destinations.length = callee.results.length ∧
      image.intentions = before ++ resumeCode ctx callee destinations ++ after ∧
      (⟨ir.frame.function, name, source.path, 4 * before.length, source.tail.headD .endFunction⟩ : CallBoundary) ∈ image.calls ∧
      (∀ pair ∈ destinations.zip callee.results,
        contextHome ctx pair.1 = .ok (resumeHome ctx pair.1)) := by
  obtain ⟨symbolic, labels, bytes, all, lowered, gathered, pools, resolved, nodes, calls⟩ :=
    static_resolution p candidate image static
  have lowered' : lowerProgram p image.allocation = .ok symbolic := by
    rw [static.allocationIdentity]
    exact lowered
  obtain ⟨fresh, output, beforeItems, afterItems, fnBuilt, fnItems, fnNodes, fnCalls⟩ :=
    lowerProgram_member lowered' lookup
  have fnRun : (lowerFunction p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (lowerFunction p image.allocation fn).run {fresh} with
    | error message => simp [lowerFunctionState, actual, bind, Except.bind] at fnBuilt
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by
        simpa [lowerFunctionState, actual, bind, Except.bind, pure, Except.pure] using fnBuilt
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  have raw := fnRun
  unfold lowerFunction at raw
  obtain ⟨layout, found, rest⟩ := run_lift_ok _ _ _ _ raw
  obtain ⟨types, checked, _⟩ := run_lift_ok _ _ _ _ rest
  let ctx := Context.mk p image.allocation fn layout types
    (layout.homes.foldl (fun map h => map.insert h.name h) {})
  have fnName := (lookup_function lookup).2
  have selected : image.allocation.frames.find? (·.function == fn.name) = some layout := by
    cases actual : image.allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, actual] at found
    | some frame =>
      have same : frame = layout := by simpa [requireSome, actual] using found
      exact congrArg some same
  have typeCheck : staticFrame p fn = .ok types := by
    cases actual : staticFrame p fn with
    | error message => simp [fromIR, actual, Except.mapError] at checked
    | ok frame =>
      have same : frame = types := by simpa [fromIR, actual, Except.mapError] using checked
      exact congrArg Except.ok same
  have context : ContextAt p image ir ctx :=
    ⟨rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some selected,
      (by simpa using List.find?_some selected : layout.function = fn.name).trans fnName,
      typeCheck, rfl⟩
  have contains := function_contains_call p image.allocation fn layout types found checked
    source member destinations name args location call
  obtain ⟨initial, chunk, chunkBefore, chunkAfter, built, chunkItems, chunkCalls⟩ :=
    contains {fresh} () output fnRun
  obtain ⟨calleeFn, callee, label, previous, calleeLookup, calleeFound, _, arity,
    returnItems, returnCall, homeLookups⟩ :=
    call_return_recipe ctx source.path (source.tail.headD .endFunction) destinations name args
      {fresh := initial} chunk built (context_home_scalar p candidate image static ir ctx context)
  have selectedCallee : image.allocation.frames.find? (·.function == name) = some callee := by
    cases actual : image.allocation.frames.find? (·.function == name) with
    | none => simp [ctx, requireSome, actual] at calleeFound
    | some frame =>
      have same : frame = callee := by simpa [ctx, requireSome, actual] using calleeFound
      exact congrArg some same
  let front := beforeItems ++ chunkBefore ++ previous
  let back := chunkAfter ++ afterItems
  have whole : symbolic.items = front ++ .label label ::
      (resumeCode ctx callee destinations).map Item.instruction ++ back := by
    rw [fnItems, chunkItems, returnItems]
    simp only [front, back, List.append_assoc]
  have marked := gatherLabels_mark front
    ((resumeCode ctx callee destinations).map Item.instruction ++ back) label labels bytes
    (by simpa only [whole, List.cons_append, List.append_assoc] using gathered)
  have resolved' : resolveItems labels all
      ((front ++ [.label label]) ++ (resumeCode ctx callee destinations).map Item.instruction ++ back)
      0 = .ok image.intentions := by
    simpa only [whole, List.append_assoc, List.singleton_append] using resolved
  obtain ⟨before, after, _, _, instructions, count⟩ :=
    resolved_instruction_slice image labels all (front ++ [.label label]) back _ resolved'
  have labelAt : labels[label]? = some (4 * before.length) := by
    have size : 4 * before.length = itemBytes front := by
      simpa only [resume_itemBytes_append, itemBytes, Nat.add_zero] using count
    simpa only [size] using marked
  have siteRun : resolveCall labels
      ⟨ctx.fn.name, name, source.path, label, source.tail.headD .endFunction⟩ =
      .ok ⟨ir.frame.function, name, source.path, 4 * before.length, source.tail.headD .endFunction⟩ := by
    have offset : labelOffset labels label = .ok (4 * before.length) := by
      change requireSome (labels[label]?) _ = _
      rw [labelAt]
      rfl
    simp only [resolveCall, offset, bind, Except.bind, pure, Except.pure]
    rw [show ctx.fn.name = ir.frame.function from fnName]
  refine ⟨ctx, callee, before, after, context, List.mem_of_find?_eq_some selectedCallee,
    by simpa using List.find?_some selectedCallee, arity, instructions, ?_, homeLookups⟩
  exact mapM_mem_of_run (resolveCall labels) symbolic.calls image.calls calls _
    (fnCalls _ (chunkCalls _ returnCall)) _ siteRun

#print axioms static_call_resume_slice
end Validator.Lower.FragmentV1.Simulation.Frames
