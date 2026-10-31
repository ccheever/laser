import SDscan.Split.Quote.ReadyModel

/-! [observed] Kernel-check the complete call-aware initialization demand.
-- @ref LLP 0002.003#34-producers — validate each proposed initialization edge.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem ready_chunks : ∀ chunk : Fin 69, readyChunk chunk.val = true := by decide +kernel
theorem ready_entry : readyAt 0 = false := by decide +kernel
theorem ready_quote : readyAt 3669 = true := by decide +kernel

theorem ready_point (i : Nat) (bound : i < 4359) : readyPointCheck i = true := by
  have chunks := ready_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  simpa only [show 64*(i/64)+i%64 = i by omega] using cell

theorem ready_call (i : Nat) (bound : i < 4359) (off : Addr) (call : Dead.code i = .branch true off)
    (needed : readyAt (i+1) = true) : readyAt i = true := by
  have checked := (Bool.and_eq_true_iff.mp (ready_point i bound)).2
  rw [call] at checked
  have edge := (Bool.and_eq_true_iff.mp checked).1
  simpa only [needed,Bool.not_true,Bool.false_or] using edge

theorem ready_edge (i j : Nat) (bound : i < 4359) (edge : j ∈ Dead.next i)
    (direct : registerBranch (Dead.code i) = false) (needed : readyAt j = true) :
    readyAt i = true ∨ i = 3200 := by
  have checked := (Bool.and_eq_true_iff.mp (ready_point i bound)).2
  have all : (Dead.next i).all (fun j => !readyAt j || readyAt i || i == 3200) = true := by
    generalize actual : Dead.code i = instruction at direct checked ⊢
    cases instruction <;> first | exact checked | skip
    case branch link off => cases link <;> first | exact checked | exact (Bool.and_eq_true_iff.mp checked).2
    case branchReg r ret => contradiction
  have selected := List.all_eq_true.mp all j edge
  simpa only [needed,Bool.not_true,Bool.false_or,Bool.or_eq_true,beq_iff_eq] using selected

#print axioms ready_edge
end SDscan.Split.Quote
