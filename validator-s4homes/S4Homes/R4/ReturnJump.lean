import S4Homes.R4.ReturnSyntax
import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnJump

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/ReturnJump.lean`; S3 source stays unchanged.
[inferred] The certified terminal branch changes only PC and lands on the
actual compact root egress. It preserves the initialized result slots.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose the final internal branch with external completion.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
open Simulation.Boundary
set_option Elab.async false

theorem return_jump (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s) (start finish : Nat)
    (slice : CodeSlice image [.branch false (BitVec.ofInt 64 ((finish : Int)-(start : Int)))] start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    Word.Segment image s (withPC s (a.imageBase+BitVec.ofNat 64 finish)) ∧
      DataRel p image a ir (withPC s (a.imageBase+BitVec.ofNat 64 finish)) := by
  obtain ⟨control,relation⟩ := data
  have snap : s.entry.input = a := relation.snapshot.1
  let instruction := Arm64.Instr.branch false (BitVec.ofInt 64 ((finish : Int)-(start : Int)))
  have located : Word.Located image [instruction] s := by
    refine ⟨⟨start/4,?_,?_,?_⟩,trivial⟩
    · have get := codeSlice_get image [instruction] start slice 0 (by simp)
      simp only [Nat.add_zero,List.getElem?_cons_zero] at get
      exact (List.getElem?_eq_some_iff.mp get).1
    · simpa only [Nat.add_zero,List.getElem?_cons_zero] using codeSlice_get image [instruction] start slice 0 (by simp)
    · rw [snap,Nat.mul_div_cancel' (Nat.dvd_of_mod_eq_zero slice.1)]
      exact pc
  constructor
  · refine ⟨[instruction],?_,located,?_⟩
    · rw [branch_execute,pc,relative_branch_pc]
    · simp [Word.Safe,instruction,Lower.accesses]
  · refine ⟨control,?_⟩
    simpa only [withPC] using relation

#print axioms return_jump
end Validator.Lower.FragmentV1.S4Homes.R4
