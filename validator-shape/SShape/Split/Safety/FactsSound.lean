import SShape.Split.Safety.Facts
import SShape.Split.Safety.State

-- @ref LLP 0002.003#34-producers — interpret the finite demand and form checks without unfolding proposal data.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem Local.form_checked (i : Nat) (bound : i < 4419) : Local.form (Certificate.source i) = true := by
  have checked := Local.checked i bound
  simp only [Local.check,Bool.and_eq_true] at checked
  exact checked.1.1.1.1

theorem Local.live_valid (i q : Nat) (bound : i < 4419) (member : q ∈ Local.live i) : q < 34 ∧ q ≠ 30 := by
  have checked := Local.checked i bound
  simp only [Local.check,Bool.and_eq_true] at checked
  exact of_decide_eq_true (List.all_eq_true.mp checked.1.1.1.2 q member)

theorem Local.uses_live (i q : Nat) (bound : i < 4419) (member : q ∈ Local.uses (Certificate.source i)) : q ∈ Local.live i := by
  have checked := Local.checked i bound
  simp only [Local.check,Bool.and_eq_true] at checked
  exact of_decide_eq_true (List.all_eq_true.mp checked.1.1.2 q member)

theorem Local.edge (i j : Nat) (bound : i < 4419) (member : j ∈ Local.next i) :
    j < 4419 ∧ ∀ q ∈ Local.live j, q ∈ Local.defs (Certificate.source i) ∨ q ∈ Local.live i := by
  have checked := Local.checked i bound
  simp only [Local.check,Bool.and_eq_true] at checked
  have found := List.all_eq_true.mp checked.1.2 j member
  simp only [Bool.and_eq_true,decide_eq_true_eq] at found
  exact ⟨found.1.1,fun q live => of_decide_eq_true (List.all_eq_true.mp found.1.2 q live)⟩

theorem Local.boundary_edge (i j : Nat) (bound : i < 4419) (member : j ∈ Local.next i)
    (boundary : Local.boundary i = true) (ordinary : Local.entry i = false) : Local.boundary j = true := by
  have checked := Local.checked i bound
  simp only [Local.check,Bool.and_eq_true] at checked
  have found := List.all_eq_true.mp checked.1.2 j member
  simp only [Bool.and_eq_true,boundary,ordinary,Bool.not_false,Bool.true_and,↓reduceIte] at found
  exact found.2

theorem Local.call_member (i : Nat) (bound : i < 4419) (off : Addr)
    (actual : Certificate.source i = .branch true off) : i ∈ Local.data.calls := by
  have checked := Local.checked i bound
  simp only [Local.check,Bool.and_eq_true] at checked
  rw [actual] at checked
  exact of_decide_eq_true checked.2

theorem source_reserved (index : Nat) (bound : index < 4419) : ReservedInstruction (Certificate.source index) :=
  STune.Split.Control.target_reserved index bound

theorem target_reserved (index : Nat) (bound : index < 4359) : ReservedInstruction (Certificate.target index) := by
  have inside : index < shapedImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have actual := Lookup.instruction index bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at actual
  rw [actual]
  exact shaped_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.getElem_mem inside)

theorem Heap.regions (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target) :
    source.entry.regions = target.entry.regions := by
  rw [heap.sourceEntry,heap.targetEntry]
  exact initial_regions run

theorem source_current (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (index : Nat) (bound : index < 4419) (pc : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (instruction : Instr)
    (located : ∃ j, j < STune.tunedImage.intentions.length ∧ STune.tunedImage.intentions[j]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*j)) : instruction = Certificate.source index := by
  obtain ⟨j,within,word,position⟩ := located
  rw [STune.DecodeFacts.instruction_count] at within
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [heap.sourceEntry]; rfl
  rw [base,pc] at position
  have encoded : BitVec.ofNat 64 (4*index) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*index < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*j < 2^64 by omega)] at numeric
  have equal : j = index := by omega
  subst j
  have lookup := Lookup.source index bound
  rw [word] at lookup
  exact lookup.symm

end SShape.Split.Safety
