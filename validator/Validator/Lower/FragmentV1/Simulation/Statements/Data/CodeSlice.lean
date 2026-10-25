import Validator.Lower.FragmentV1.Simulation.Statements.InitialExpression
import Validator.Lower.FragmentV1.Simulation.Expressions.Slices

/-!
[inferred] Straight-line data recipes are extracted from the same global
resolved stream as the preceding expression, retaining their actual offset.
-- @ref LLP 0002.003#34-producers — locate home and field instructions from certificate substreams.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

def CodeSlice (image : Image) (code : List Arm64.Instr) (start : Nat) : Prop :=
  start % 4 = 0 ∧ start + 4*code.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take code.length = code

theorem codeSlice_of_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) (stream : Stream image)
    (before after : List Item) (code : List Arm64.Instr)
    (items : stream.symbolic.items = before ++ code.map Item.instruction ++ after) :
    CodeSlice image code (itemBytes before) := by
  have resolved : resolveItems stream.labels stream.allLabels (before ++ (code.map Item.instruction ++ after)) 0 =
      .ok image.intentions := by simpa only [items, List.append_assoc] using stream.instructions
  obtain ⟨first, rest, hf, hr, whole⟩ := resolveItems_split resolved
  obtain ⟨middle, last, hm, hl, parts⟩ := resolveItems_split hr
  rw [Simulation.Expressions.resolve_instructions] at hm
  have same : code = middle := Except.ok.inj hm
  subst middle
  have firstLength := resolveItems_length before 0 stream.labels stream.allLabels first hf
  have shape : image.intentions = first ++ (code ++ last) := whole.trans (congrArg (first ++ ·) parts)
  refine ⟨?_, ?_, ?_⟩
  · rw [firstLength]; omega
  · rw [firstLength, static.placement.2.1, shape, List.length_append, List.length_append]
    omega
  · rw [firstLength, shape]
    simp only [Nat.mul_div_cancel_left _ (by decide : 0 < 4), List.drop_left, List.take_left]

theorem CodeSlice.located {image : Image} {a : EntryInput} {s : FragmentV1Machine.State}
    {code : List Arm64.Instr} {start : Nat} (slice : CodeSlice image code start)
    (linear : Recipe.linear code = true) (snapshot : s.entry.input = a)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) : Word.Located image code s :=
  Simulation.Expressions.located_slice image a s start code linear slice.2.2 slice.1 snapshot pc

theorem action_items {action : Build Unit} {code : List Arm64.Instr}
    (recipe : ActionCode action code) {input output : BuildState}
    (run : action.run input = .ok ((), output)) :
    output.items.reverse = input.items.reverse ++ code.map Item.instruction := by
  rw [recipe] at run
  have same := congrArg Prod.snd (Except.ok.inj run)
  dsimp only at same
  rw [← same]
  simp only [List.reverse_append, ← List.map_reverse, List.reverse_reverse]

#print axioms codeSlice_of_stream
end Validator.Lower.FragmentV1.Simulation.Statements.Data
