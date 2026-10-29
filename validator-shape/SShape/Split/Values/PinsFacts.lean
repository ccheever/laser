import SShape.Split.Values.Checks.S0
import SShape.Split.Values.Checks.S1
import SShape.Split.Values.Checks.S2
import SShape.Split.Values.Checks.S3
import SShape.Split.Values.Checks.S4
import SShape.Split.Values.Checks.S5
import SShape.Split.Values.Checks.S6
import SShape.Split.Values.Checks.S7
import SShape.Split.Values.Checks.S8

-- @ref LLP 0002.003#34-producers — expose only checked operand and local-region facts.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] demands Certificate.proposal

theorem small_chunks (chunk : Nat) (bound : chunk < 9) : smallChunk chunk = true := by
  match chunk with
  | 0 => exact Checks.s_0
  | 1 => exact Checks.s_1
  | 2 => exact Checks.s_2
  | 3 => exact Checks.s_3
  | 4 => exact Checks.s_4
  | 5 => exact Checks.s_5
  | 6 => exact Checks.s_6
  | 7 => exact Checks.s_7
  | 8 => exact Checks.s_8
  | n+9 => omega

theorem small_checked (index : Nat) (bound : index < 4419) : smallCheck index = true := by
  have checked := small_chunks (index/512) (by omega)
  have item := List.all_eq_true.mp checked (index%512)
    (List.mem_range.mpr (show index%512 < min 512 (4419-512*(index/512)) by omega))
  have restore : 512*(index/512)+index%512 = index := by omega
  simpa only [restore] using item

theorem live_locations (index : Nat) (bound : index < 4419) (q : Nat) (member : q ∈ (demand index).live) : q < 31 ∨ q = 32 := by
  have checked := small_checked index bound
  simp only [smallCheck,Bool.and_eq_true] at checked
  exact of_decide_eq_true (List.all_eq_true.mp checked.1.1.1.1 q member)

theorem memory_pins (index : Nat) (bound : index < 4419) : memoryPins (Certificate.source index) (demand index).uses = true := by
  have checked := small_checked index bound
  simp only [smallCheck,Bool.and_eq_true] at checked
  exact (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked.1.1.1.2).1).1

theorem fixed_defs (index : Nat) (bound : index < 4419) : fixedDefs (Certificate.source index) (demand index).defs = true := by
  have checked := small_checked index bound
  simp only [smallCheck,Bool.and_eq_true] at checked
  exact (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked.1.1.1.2).1).2

theorem branch_alignment (index : Nat) (bound : index < 4419) : branchAlignment index (Certificate.source index) = true := by
  have checked := small_checked index bound
  simp only [smallCheck,Bool.and_eq_true] at checked
  exact (Bool.and_eq_true_iff.mp checked.1.1.1.2).2

theorem adr_pool (index : Nat) (bound : index < 4419) (rd : Reg) (off : Addr)
    (actual : Certificate.source index = .adr false rd off) : 17676 ≤ (BitVec.ofNat 64 (4*index)+off).toNat := by
  have checked := small_checked index bound
  simp only [smallCheck,Bool.and_eq_true] at checked
  have found := checked.1.1.2
  rw [actual] at found
  exact of_decide_eq_true found

theorem boundary_next (index : Nat) (bound : index < 4419) (atBoundary : boundary index = true)
    (ordinary : special index = false) (next : Nat) (member : next ∈ (demand index).next) : boundary next = true := by
  have checked := small_checked index bound
  simp only [smallCheck,Bool.and_eq_true] at checked
  have found := checked.1.2
  rw [atBoundary,ordinary] at found
  exact List.all_eq_true.mp found next member

theorem special_boundary (index : Nat) (bound : index < 4419) (atBoundary : boundary index = true)
    (changed : special index = true) : index ∈ [76,3362,3390,1844,3934] := by
  have checked := small_checked index bound
  simp only [smallCheck,Bool.and_eq_true] at checked
  have found := checked.2
  rw [atBoundary,changed] at found
  exact of_decide_eq_true found

end SShape.Split.Values
