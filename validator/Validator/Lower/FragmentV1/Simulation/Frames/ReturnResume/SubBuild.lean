import Validator.Lower.FragmentV1.Simulation.Frames.EgressSlice
import Validator.Lower.FragmentV1.Simulation.Frames.Build

/-!
[inferred] Structural extraction of one builder from a surrounding recipe.
The witnesses retain fresh-label input and metadata inclusion, as well as
the actual contiguous item stream.
-- @ref LLP 0002.003#34-producers — extract calls inside structured source syntax without assuming another simulation row.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

def SubBuild (inner : Build Unit) (outer : Build α) : Prop :=
  ∀ input value output, outer.run input = .ok (value, output) →
    ∃ fresh chunk before after,
      inner.run {fresh} = .ok ((), chunk) ∧
      output.items.reverse = before ++ chunk.items.reverse ++ after ∧
      (∀ site ∈ chunk.calls, site ∈ output.calls)

theorem subBuild_self (inner : Build Unit) (tail : Tail inner) : SubBuild inner inner := by
  intro input value output run
  cases value
  obtain ⟨chunk, isolated, same⟩ := isolate tail run
  refine ⟨input.fresh, chunk, input.items.reverse, [], isolated, ?_, ?_⟩
  · rw [same]
    simp only [appendTail, List.reverse_append, List.append_nil]
  · intro site member
    rw [same]
    exact List.mem_append_left _ member

theorem subBuild_left {inner : Build Unit} {action : Build α} {next : α → Build β}
    (contains : SubBuild inner action) (tail : ∀ value, Tail (next value)) :
    SubBuild inner (action >>= next) := by
  intro input value output run
  obtain ⟨middleValue, middle, first, last⟩ := run_bind_ok run
  obtain ⟨fresh, chunk, before, after, built, items, calls⟩ := contains input middleValue middle first
  obtain ⟨suffix, _, same⟩ := isolate (tail middleValue) last
  refine ⟨fresh, chunk, before, after ++ suffix.items.reverse, built, ?_, ?_⟩
  · rw [same]
    simp only [appendTail, List.reverse_append, items, List.append_assoc]
  · intro site member
    rw [same]
    exact List.mem_append_right _ (calls site member)

theorem subBuild_right {inner : Build Unit} {action : Build α} {next : α → Build β}
    (contains : ∀ value, SubBuild inner (next value)) : SubBuild inner (action >>= next) := by
  intro input value output run
  obtain ⟨middleValue, middle, _, last⟩ := run_bind_ok run
  exact contains middleValue middle value output last

end Validator.Lower.FragmentV1.Simulation.Frames
