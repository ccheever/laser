import SDscan.Split.Quote.LinkActions

/-! [observed] Scan-line entry has one static predecessor, its caller at
737. The quote return home has one direct saved-LR store, at entry 3200.
-- @ref LLP 0002.003#34-producers — verify unique origins against the complete source CFG.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def savedPointCheck (i : Nat) : Bool :=
  (!(Dead.next i).contains 3200 || i == 737) &&
    (if linkSlot (Dead.code i) == some (false,0x49f0) then i == 3200 else true)

def savedChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => savedPointCheck (64*chunk+k)

theorem saved_chunks : ∀ chunk : Fin 69, savedChunk chunk.val = true := by decide +kernel

theorem saved_point (i : Nat) (bound : i < 4359) : savedPointCheck i = true := by
  have chunks := saved_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  simpa only [show 64*(i/64)+i%64 = i by omega] using cell

theorem callee_predecessor (i : Nat) (bound : i < 4359) (edge : 3200 ∈ Dead.next i) : i = 737 := by
  have checked := (Bool.and_eq_true_iff.mp (saved_point i bound)).1
  have present : (Dead.next i).contains 3200 = true := List.contains_iff_mem.mpr edge
  simpa only [present,Bool.not_true,Bool.false_or,beq_iff_eq] using checked

theorem quote_saved_unique (i : Nat) (bound : i < 4359) (slot : linkSlot (Dead.code i) = some (false,0x49f0)) : i = 3200 := by
  have checked := (Bool.and_eq_true_iff.mp (saved_point i bound)).2
  simpa [slot] using checked

theorem quote_saved_member : (0x49f0 : Nat) ∈ SPromote.Context.links := by decide +kernel
theorem callee_call : Dead.code 737 = .branch true 0x267c := by decide +kernel
theorem quote_saved_instruction : Dead.code 3200 = .memory false .x 30 6 (.offset 0x49f0) := by decide +kernel

end SDscan.Split.Quote
