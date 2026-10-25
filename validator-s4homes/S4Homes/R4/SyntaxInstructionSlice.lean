import S4Homes.R4.SyntaxSliceExtraction

/-!
[observed] Adapted from S3's `Simulation/Boundary/InstructionSlice.lean`.
[inferred] Transport its syntax argument to the actual S4 builder; S3's
certificate accumulator is a distinct type from the allocator accumulator.
-- @ref LLP 0002.003#118-s4-the-route — extract syntax from configured compilation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Boundary (CodeSlice)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem codeSlice_resolved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : R4.Static p candidate image) (before items after : List Item) (labels all : Labels)
    (code : List Arm64.Instr)
    (hi : resolveItems labels all (before++items++after) 0 = .ok image.intentions)
    (hc : resolveItems labels all items (itemBytes before) = .ok code) :
    CodeSlice image code (itemBytes before) := by
  obtain ⟨prefix_,rest,hprefix,hrest,he⟩ := resolveItems_split labels all before (items++after) 0 image.intentions
    (by simpa only [List.append_assoc] using hi)
  simp only [Nat.zero_add] at hrest
  obtain ⟨actual,suffix_,hactual,hsuffix,heRest⟩ := resolveItems_split labels all items after (itemBytes before) rest hrest
  have actualEq : actual = code := Except.ok.inj (hactual.symm.trans hc)
  subst actual
  have size := resolveItems_size labels all before 0 prefix_ hprefix
  have lengths : image.intentions.length = prefix_.length+code.length+suffix_.length := by
    simp only [he,heRest,List.length_append,Nat.add_assoc]
  refine ⟨itemBytes_aligned before,?_,?_⟩
  · have := h.placement.2.1
    rw [size]
    omega
  · rw [size,he,heRest]
    simp

theorem codeSlice_instruction (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : R4.Static p candidate image) (before after : List Item) (labels all : Labels)
    (code : List Arm64.Instr)
    (hi : resolveItems labels all (before++code.map Item.instruction++after) 0 = .ok image.intentions) :
    CodeSlice image code (itemBytes before) :=
  codeSlice_resolved p candidate image h before (code.map Item.instruction) after labels all code hi
    (resolve_instructionItems labels all code (itemBytes before))

end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
