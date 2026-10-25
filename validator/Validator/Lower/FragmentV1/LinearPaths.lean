import Validator.Lower.FragmentV1.Fallthrough

/-!
[inferred] Static intention slices plus one entry PC establish all dynamic
locations for a straight-line recipe. No per-instruction location hypothesis
is left to the client, and stores do not affect this syntactic PC argument.
-- @ref LLP 0002.003#34-producers — derive dynamic locations from certificate slices.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Word
set_option backward.isDefEq.respectTransparency false

theorem located_of_linear_slice (image : Image) (code : List Arm64.Instr)
    (s : FragmentV1Machine.State) (start : Nat)
    (hlinear : Recipe.linear code = true)
    (hcode : ∀ j, j < code.length → image.intentions[start+j]? = code[j]?)
    (hpc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*start)) :
    Located image code s := by
  induction code generalizing s start with
  | nil => trivial
  | cons i rest ih =>
    have hi : image.intentions[start]? = some i := by simpa using hcode 0 (by simp)
    have hlength := (List.getElem?_eq_some_iff.mp hi).1
    have hh : Recipe.sequential i = true ∧ Recipe.linear rest = true := by
      simpa only [Recipe.linear_cons, Bool.and_eq_true] using hlinear
    refine ⟨⟨start,hlength,hi,hpc⟩, ih (exec i s) (start+1) hh.2 ?_ ?_⟩
    · intro j hj
      simpa [Nat.add_assoc, Nat.add_comm 1] using hcode (j+1) (by simp; omega)
    · change (Arm64.exec i s.machine).pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(start+1))
      rw [Recipe.sequential_pc i s.machine hh.1, hpc]
      exact Recipe.advance_add s.entry.input.imageBase start 1

theorem located_of_linear_prefix (image : Image) (code rest : List Arm64.Instr)
    (s : FragmentV1Machine.State) (hlinear : Recipe.linear code = true)
    (hcode : image.intentions = code++rest)
    (hpc : s.machine.pc = s.entry.input.imageBase) : Located image code s := by
  apply located_of_linear_slice image code s 0 hlinear
  · intro j hj
    rw [hcode, Nat.zero_add, List.getElem?_append_left hj]
  · simpa using hpc

#print axioms located_of_linear_slice
#print axioms located_of_linear_prefix
end Word
end Validator.Lower.FragmentV1
