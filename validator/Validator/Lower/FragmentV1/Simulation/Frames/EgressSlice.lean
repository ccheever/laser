import Validator.Lower.FragmentV1.Simulation.Frames.Return
import Validator.Lower.FragmentV1.Simulation.Frames.Context

/-!
[inferred] Recover the actual non-entry egress instruction slice from the
shared lowering certificate. This locates the recipe in the image; tying an
arbitrary runtime end node to that slice remains a control-metadata obligation.
-- @ref LLP 0002.003#34-producers — extract return code from successful symbolic lowering rather than assume its presence.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

theorem run_bind_ok {α β : Type} {action : Build α} {next : α → Build β}
    {input : BuildState} {output : β × BuildState}
    (run : (action >>= next).run input = .ok output) :
    ∃ value middle, action.run input = .ok (value, middle) ∧ (next value).run middle = .ok output := by
  change (do let (value, middle) ← action.run input; (next value).run middle) = .ok output at run
  cases first : action.run input with
  | error message => simp [first, bind, Except.bind] at run
  | ok pair =>
    rcases pair with ⟨value, middle⟩
    exact ⟨value, middle, rfl, by simpa only [first, bind, Except.bind] using run⟩

theorem run_lift_ok {α β : Type} (action : LowerM α) (next : α → Build β)
    (input : BuildState) (output : β × BuildState)
    (run : (monadLift action >>= next).run input = .ok output) :
    ∃ value, action = .ok value ∧ (next value).run input = .ok output := by
  cases action with
  | error message => cases run
  | ok value => exact ⟨value, rfl, run⟩

theorem lowerFunction_egress (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (input output : BuildState) (nonentry : fn.name ≠ p.entry.function)
    (run : (lowerFunction p allocation fn).run input = .ok ((), output)) :
    ∃ layout ∈ allocation.frames, layout.function = fn.name ∧ ∃ previous,
      output.items = (nestedReturn layout).reverse.map Item.instruction ++ previous := by
  unfold lowerFunction at run
  obtain ⟨layout, found, h1⟩ := run_lift_ok _ _ _ _ run
  obtain ⟨types, _, h2⟩ := run_lift_ok _ _ _ _ h1
  obtain ⟨_, s3, _, h3⟩ := run_bind_ok h2
  have entry : (fn.name == p.entry.function) = false := by simpa using nonentry
  simp only [entry, Bool.false_eq_true, ite_false] at h3
  obtain ⟨_, s4, _, h4⟩ := run_bind_ok h3
  obtain ⟨_, s5, _, h5⟩ := run_bind_ok h4
  obtain ⟨_, s6, _, h6⟩ := run_bind_ok h5
  obtain ⟨_, s7, _, h7⟩ := run_bind_ok h6
  obtain ⟨_, s8, _, h8⟩ := run_bind_ok h7
  obtain ⟨_, s9, _, h9⟩ := run_bind_ok h8
  obtain ⟨_, s10, _, h10⟩ := run_bind_ok h9
  have tail := nestedReturn_recipe layout s10
  have outputEq : output = {s10 with items := (nestedReturn layout).reverse.map Item.instruction ++ s10.items} :=
    (congrArg Prod.snd (Except.ok.inj (tail.symm.trans h10))).symm
  have selected : allocation.frames.find? (·.function == fn.name) = some layout := by
    cases lookup : allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, lookup] at found
    | some actual =>
      have same : actual = layout := by simpa only [requireSome, lookup, Except.ok.injEq] using found
      exact congrArg some same
  refine ⟨layout, List.mem_of_find?_eq_some selected, ?_, s10.items, ?_⟩
  · simpa using List.find?_some selected
  · rw [outputEq]

theorem static_egress_slice (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (nonentry : fn.name ≠ p.entry.function) :
    ∃ layout ∈ image.allocation.frames, layout.function = fn.name ∧ ∃ before after,
      image.intentions = before ++ nestedReturn layout ++ after := by
  obtain ⟨symbolic, labels, _, all, lowered, _, _, resolved, _⟩ := static_resolution p candidate image static
  have lowered' : lowerProgram p image.allocation = .ok symbolic := by
    rw [static.allocationIdentity]
    exact lowered
  obtain ⟨fresh, output, beforeItems, afterItems, loweredFunction, items, _⟩ := lowerProgram_member lowered' lookup
  have run : (lowerFunction p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (lowerFunction p image.allocation fn).run {fresh} with
    | error message => simp [lowerFunctionState, actual, bind, Except.bind] at loweredFunction
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by simpa [lowerFunctionState, actual, bind, Except.bind, pure, Except.pure] using loweredFunction
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  obtain ⟨layout, member, function, previous, suffix⟩ := lowerFunction_egress p image.allocation fn {fresh} output nonentry run
  have whole : symbolic.items = (beforeItems ++ previous.reverse) ++
      (nestedReturn layout).map Item.instruction ++ afterItems := by
    rw [items, suffix]
    simp only [List.reverse_append, List.map_reverse, List.reverse_reverse, List.append_assoc]
  rw [whole] at resolved
  obtain ⟨before, after, _, _, instructions, _⟩ := resolved_instruction_slice image labels all
    (beforeItems ++ previous.reverse) afterItems (nestedReturn layout) resolved
  exact ⟨layout, member, function, before, after, instructions⟩

#print axioms lowerFunction_egress
#print axioms static_egress_slice

end Validator.Lower.FragmentV1.Simulation.Frames
