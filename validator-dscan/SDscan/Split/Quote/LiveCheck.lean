import SDscan.Split.Quote.PureLive

/-! [inferred] Check compatibility between the actual scalar instruction
summaries and the seven-bit scratch-demand certificate. No register-value
semantics is decided by this finite check.
-- @ref LLP 0002.003#34-producers — connect scalar summaries with the checked liveness masks.
-/
namespace SDscan.Split.Quote.LiveCheck
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def pure (instruction : Instr) : Bool :=
  !SPromote.PureSound.supported instruction ||
  match SPromote.Static.effects instruction with
  | none => false
  | some summary => decide (
    (8 ∈ summary.uses → (Dead.effects instruction).1.testBit 0 = true) ∧
    (8 ∈ summary.definitions ↔ (Dead.effects instruction).2.testBit 0 = true) ∧
    (∀ r : Fin 6, (Dead.effects instruction).2.testBit (r.val+1) = false))

def check (i : Nat) : Bool := decide (Dead.live i < 128 ∧ (Dead.effects (Dead.code i)).2 < 128) && pure (Dead.code i)
def chunk (c : Nat) : Bool := (List.range (min 64 (4359-64*c))).all (fun j => check (64*c+j))

theorem group0 : ∀ c : Fin 8, chunk c.val = true := by decide +kernel
theorem group1 : ∀ c : Fin 8, chunk (8+c.val) = true := by decide +kernel
theorem group2 : ∀ c : Fin 8, chunk (16+c.val) = true := by decide +kernel
theorem group3 : ∀ c : Fin 8, chunk (24+c.val) = true := by decide +kernel
theorem group4 : ∀ c : Fin 8, chunk (32+c.val) = true := by decide +kernel
theorem group5 : ∀ c : Fin 8, chunk (40+c.val) = true := by decide +kernel
theorem group6 : ∀ c : Fin 8, chunk (48+c.val) = true := by decide +kernel
theorem group7 : ∀ c : Fin 8, chunk (56+c.val) = true := by decide +kernel
theorem group8 : ∀ c : Fin 5, chunk (64+c.val) = true := by decide +kernel

theorem chunks (c : Fin 69) : chunk c.val = true := by
  have bound := c.isLt
  by_cases g0 : c.val < 8
  · exact group0 ⟨c.val,g0⟩
  by_cases g1 : c.val < 16
  · simpa only [Nat.add_sub_of_le (by omega : 8 ≤ c.val)] using group1 ⟨c.val-8,by omega⟩
  by_cases g2 : c.val < 24
  · simpa only [Nat.add_sub_of_le (by omega : 16 ≤ c.val)] using group2 ⟨c.val-16,by omega⟩
  by_cases g3 : c.val < 32
  · simpa only [Nat.add_sub_of_le (by omega : 24 ≤ c.val)] using group3 ⟨c.val-24,by omega⟩
  by_cases g4 : c.val < 40
  · simpa only [Nat.add_sub_of_le (by omega : 32 ≤ c.val)] using group4 ⟨c.val-32,by omega⟩
  by_cases g5 : c.val < 48
  · simpa only [Nat.add_sub_of_le (by omega : 40 ≤ c.val)] using group5 ⟨c.val-40,by omega⟩
  by_cases g6 : c.val < 56
  · simpa only [Nat.add_sub_of_le (by omega : 48 ≤ c.val)] using group6 ⟨c.val-48,by omega⟩
  by_cases g7 : c.val < 64
  · simpa only [Nat.add_sub_of_le (by omega : 56 ≤ c.val)] using group7 ⟨c.val-56,by omega⟩
  · simpa only [Nat.add_sub_of_le (by omega : 64 ≤ c.val)] using group8 ⟨c.val-64,by omega⟩

theorem checked (i : Nat) (bound : i < 4359) : check i = true := by
  have chunkBound : i/64 < 69 := by omega
  have checked := chunks ⟨i/64,chunkBound⟩
  unfold chunk at checked
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp checked (i%64) (List.mem_range.mpr offsetBound)
  simpa only [Nat.div_add_mod] using cell

#print axioms group0
end SDscan.Split.Quote.LiveCheck
