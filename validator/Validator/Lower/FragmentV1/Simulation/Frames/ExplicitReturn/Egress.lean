import Validator.Lower.FragmentV1.Simulation.Frames.EgressSlice

/-!
[inferred] The branch target's own label is immediately before nested egress,
so its resolved byte is the actual start of that instruction slice.
-- @ref LLP 0002.003#34-producers — retain the egress label when extracting the function suffix.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.Explicit
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

theorem lowerFunction_egress_label (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (input output : BuildState) (nonentry : fn.name ≠ p.entry.function)
    (run : (lowerFunction p allocation fn).run input = .ok ((), output)) :
    ∃ layout ∈ allocation.frames, layout.function = fn.name ∧ ∃ previous,
      output.items.reverse = previous ++ .label (returnLabel fn.name) :: (nestedReturn layout).map Item.instruction := by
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
  obtain ⟨u, s9, marked, h9⟩ := run_bind_ok h8
  cases u
  obtain ⟨u, s10, added, h10⟩ := run_bind_ok h9
  cases u
  have markEq : s9.items = .label (returnLabel fn.name) :: s8.items :=
    (congrArg (fun pair => pair.2.items) (Except.ok.inj marked)).symm
  have addEq : s10.items = s9.items := (congrArg (fun pair => pair.2.items) (Except.ok.inj added)).symm
  have recipe := nestedReturn_recipe layout s10
  have outputEq : output = {s10 with items := (nestedReturn layout).reverse.map Item.instruction ++ s10.items} :=
    (congrArg Prod.snd (Except.ok.inj (recipe.symm.trans h10))).symm
  have selected : allocation.frames.find? (·.function == fn.name) = some layout := by
    cases lookup : allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, lookup] at found
    | some actual =>
      have same : actual = layout := by simpa only [requireSome, lookup, Except.ok.injEq] using found
      exact congrArg some same
  refine ⟨layout, List.mem_of_find?_eq_some selected, by simpa using List.find?_some selected, s8.items.reverse, ?_⟩
  simp only [outputEq, addEq, markEq, List.reverse_append, List.reverse_cons, List.map_reverse,
    List.reverse_reverse, List.append_assoc, List.singleton_append]

#print axioms lowerFunction_egress_label
end Validator.Lower.FragmentV1.Simulation.Frames.Explicit
