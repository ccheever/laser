import SDscan.Split.Quote.FrameStores

/-! [observed] Exact source-descriptor stores and their physical origins.
-- @ref LLP 0002.003#34-producers — check the source-pointer provenance sites against the full predecessor.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def sourceHomes : List Nat := [0x4ca0,0x47c8]
def protectedHomes : List Nat := SPromote.Context.links++sourceHomes

def sourceHomePointCheck (i : Nat) : Bool :=
  (!(Dead.next i).contains 0) && (!(Dead.next i).contains 701 || i == 700) &&
    (match Dead.code i with
      | .memory false size _ base (.offset off) =>
        base != 6 || i == 0 || i == 701 ||
          decide (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∉ sourceHomes)
      | _ => true)

def sourceHomeChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => sourceHomePointCheck (64*chunk+k)

theorem source_home_chunks : ∀ chunk : Fin 69, sourceHomeChunk chunk.val = true := by decide +kernel

theorem source_home_point (i : Nat) (bound : i < 4359) : sourceHomePointCheck i = true := by
  have chunks := source_home_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  simpa only [show 64*(i/64)+i%64 = i by omega] using cell

theorem source_home_predecessor (i j : Nat) (bound : i < 4359) (edge : j ∈ Dead.next i)
    (wanted : j = 0 ∨ j = 701) : j = 701 ∧ i = 700 := by
  have checked := Bool.and_eq_true_iff.mp (source_home_point i bound)
  have first := Bool.and_eq_true_iff.mp checked.1
  rcases wanted with rfl | rfl
  · have present : (Dead.next i).contains 0 = true := List.contains_iff_mem.mpr edge
    have absent := first.1
    rw [present] at absent
    contradiction
  · have present : (Dead.next i).contains 701 = true := List.contains_iff_mem.mpr edge
    exact ⟨rfl,by simpa only [present,Bool.not_true,Bool.false_or,beq_iff_eq] using first.2⟩

theorem source_store_0 : Dead.code 0 = .memory false .x 0 6 (.offset 0x4ca0) := by decide +kernel
theorem source_load_700 : Dead.code 700 = .memory true .x 0 6 (.offset 0x4ca0) := by decide +kernel
theorem source_store_701 : Dead.code 701 = .memory false .x 0 6 (.offset 0x47c8) := by decide +kernel

end SDscan.Split.Quote
