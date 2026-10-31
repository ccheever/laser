import SDscan.Split.Quote.SourceCheck8

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble the literal predecessor prefix checks.
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

 theorem source_checked (j : Fin 69) : sourceCheck j.val = true := by
  have blockBound : j.val/8 < 9 := by have := j.isLt; omega
  generalize h : j.val/8 = block at *
  match block with
  | 0 =>
    have restore : 0+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_0 ⟨j.val%8,by omega⟩
  | 1 =>
    have restore : 8+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_1 ⟨j.val%8,by omega⟩
  | 2 =>
    have restore : 16+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_2 ⟨j.val%8,by omega⟩
  | 3 =>
    have restore : 24+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_3 ⟨j.val%8,by omega⟩
  | 4 =>
    have restore : 32+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_4 ⟨j.val%8,by omega⟩
  | 5 =>
    have restore : 40+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_5 ⟨j.val%8,by omega⟩
  | 6 =>
    have restore : 48+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_6 ⟨j.val%8,by omega⟩
  | 7 =>
    have restore : 56+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_7 ⟨j.val%8,by omega⟩
  | 8 =>
    have restore : 64+j.val%8 = j.val := by omega
    simpa only [restore] using source_checked_8 ⟨j.val%8,by omega⟩
  | rest+9 => omega

 theorem source_decode_reserved (i : Nat) (bound : i < 4359) :
    Arm64.decode ((before 2).words[i]!) = some (Dead.code i) ∧ ReservedInstruction (Dead.code i) := by
  have chunks := source_checked ⟨i/64,by omega⟩
  unfold sourceCheck at chunks
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(i/64)+i%64 = i := by omega
  simp only [restore,Bool.and_eq_true,decide_eq_true_eq] at cell
  exact ⟨cell.1,reservedCheck_sound _ cell.2⟩

#print axioms source_decode_reserved
end SDscan.Split.Quote
