import Validator.Lower.FragmentV1.Simulation.Boundary.SliceExtraction
import Validator.Lower.FragmentV1.LinearPaths

/-!
[inferred] Literal result-store and egress recipes use the same resolved
sublist extraction as expressions, then derive dynamic instruction locations.
-- @ref LLP 0002.003#34-producers — locate compact boundary code at actual PCs.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
set_option Elab.async false

def CodeSlice (image : Image) (code : List Arm64.Instr) (start : Nat) : Prop :=
  start % 4 = 0 ∧ start+4*code.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take code.length = code

theorem codeSlice_resolved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (before items after : List Item) (labels all : Labels)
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
    (h : Static p candidate image) (before after : List Item) (labels all : Labels)
    (code : List Arm64.Instr)
    (hi : resolveItems labels all (before++code.map Item.instruction++after) 0 = .ok image.intentions) :
    CodeSlice image code (itemBytes before) :=
  codeSlice_resolved p candidate image h before (code.map Item.instruction) after labels all code hi
    (resolve_instructionItems labels all code (itemBytes before))

theorem codeSlice_get (image : Image) (code : List Arm64.Instr) (start : Nat)
    (h : CodeSlice image code start) (j : Nat) (hj : j < code.length) :
    image.intentions[start/4+j]? = code[j]? := by
  have he := congrArg (fun xs : List Arm64.Instr => xs[j]?) h.2.2
  simpa only [List.getElem?_take,hj,decide_true,ite_true,List.getElem?_drop] using he

theorem codeSlice_located (image : Image) (a : EntryInput) (ir : Config) (p : Program)
    (code : List Arm64.Instr) (start : Nat) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (h : CodeSlice image code start)
    (linear : Recipe.linear code = true) (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    Word.Located image code s := by
  obtain ⟨_,relation⟩ := data
  have snap : s.entry.input = a := relation.snapshot.1
  apply Word.located_of_linear_slice image code s (start/4) linear (codeSlice_get image code start h)
  rw [snap,Nat.mul_div_cancel' (Nat.dvd_of_mod_eq_zero h.1)]
  exact pc

#print axioms codeSlice_instruction
#print axioms codeSlice_located
end Validator.Lower.FragmentV1.Simulation.Boundary
