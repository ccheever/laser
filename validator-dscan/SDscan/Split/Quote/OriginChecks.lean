import SDscan.Split.Quote.BranchFlow
import SDscan.Split.Quote.FrameReads

/-! [observed] Check branch alignment, direct-frame extents and the sole
register-branch form against every decoded source word.
-- @ref LLP 0002.003#34-producers — finite checks bind reduced invariants to the exact predecessor.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def originPointCheck (i : Nat) : Bool :=
  branchOffsetCheck (Dead.code i) && frameReadCheck (Dead.code i) &&
    (if registerBranch (Dead.code i) then decide (Dead.code i = .branchReg 30 true) else true)

def originChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => originPointCheck (64*chunk+k)

theorem origin_chunks : ∀ chunk : Fin 69, originChunk chunk.val = true := by decide +kernel

theorem origin_point (i : Nat) (bound : i < 4359) :
    branchOffsetCheck (Dead.code i) = true ∧ frameReadCheck (Dead.code i) = true ∧
      (registerBranch (Dead.code i) = true → Dead.code i = .branchReg 30 true) := by
  have chunks := origin_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(i/64)+i%64 = i := by omega
  simp only [restore,originPointCheck,Bool.and_eq_true] at cell
  exact ⟨cell.1.1,cell.1.2,fun yes => of_decide_eq_true (by simpa only [yes,ite_true] using cell.2)⟩

#print axioms origin_point
end SDscan.Split.Quote
