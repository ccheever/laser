import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.ControlBuild

/-!
[observed] Syntax port of `S4Homes/R3/Data/Contains.lean` to the atomic recipe builder.

[inferred] Locate the top-level recipeExpression evaluations used by non-frame
source transitions inside their enclosing recipeStatement recipes. Substreams retain
the actual fresh-label supply and all code emitted before and after them.
-- @ref LLP 0002.003#34-producers — extract evaluated recipeExpression occurrences from certificate syntax.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def Contains (part : Build α) (whole : Build β) : Prop :=
  ∀ input value output, whole.run input = .ok (value, output) →
    ∃ fresh actual isolated before after,
      part.run {fresh} = .ok (actual, isolated) ∧
      output.items.reverse = before ++ isolated.items.reverse ++ after ∧
      ∀ node ∈ isolated.nodes, node ∈ output.nodes

theorem contains_self (part : Build α) (h : Tail part) : Contains part part := by
  intro input value output hr
  obtain ⟨isolated, hi, he⟩ := isolate h hr
  refine ⟨input.fresh, value, isolated, input.items.reverse, [], hi,
    by simp [he, appendTail, List.reverse_append], ?_⟩
  intro node hn
  simp [he, appendTail, hn]

theorem contains_bind_left (part : Build α) (first : Build β) (next : β → Build γ)
    (hf : Contains part first) (hn : ∀ value, Tail (next value)) :
    Contains part (first >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, hfirst, hnext⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨middle, state⟩
  obtain ⟨fresh, actual, isolated, before, after, hp, hi, hnodes⟩ := hf input middle state hfirst
  obtain ⟨last, _, he⟩ := isolate (hn middle) hnext
  refine ⟨fresh, actual, isolated, before, after++last.items.reverse, hp, ?_, ?_⟩
  · simp only [he, appendTail, List.reverse_append, hi, List.append_assoc]
  · intro node hm
    simp [he, appendTail, hnodes node hm]

theorem contains_bind_right (part : Build α) (first : Build β) (next : β → Build γ)
    (hn : ∀ value, Contains part (next value)) : Contains part (first >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, _, hnext⟩ := (bind_ok _ _ _).mp h
  exact hn pair.1 pair.2 value output hnext

theorem contains_trans {part : Build α} {middle : Build β} {whole : Build γ}
    (hp : Contains part middle) (hm : Contains middle whole) : Contains part whole := by
  intro input value output h
  obtain ⟨fresh, actual, isolated, before, after, hr, hi, hn⟩ := hm input value output h
  obtain ⟨innerFresh, innerValue, innerOutput, innerBefore, innerAfter, innerRun, innerItems, innerNodes⟩ :=
    hp {fresh} actual isolated hr
  refine ⟨innerFresh, innerValue, innerOutput, before++innerBefore, innerAfter++after, innerRun, ?_, ?_⟩
  · simp only [hi, innerItems, List.append_assoc]
  · intro node member
    exact hn node (innerNodes node member)

theorem contains_if (part : Build α) (condition : Prop) [Decidable condition] (yes no : Build β)
    (hy : Contains part yes) (hn : Contains part no) : Contains part (if condition then yes else no) := by
  split <;> assumption

theorem contains_lift_ok (part : Build α) (action : LowerM β) (value : β) (next : β → Build γ)
    (ha : action = .ok value) (hn : Contains part (next value)) :
    Contains part (monadLift action >>= next) := by
  rw [ha]
  intro input result output h
  exact hn input result output h


end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
