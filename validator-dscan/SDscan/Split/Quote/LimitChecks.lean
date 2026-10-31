import SDscan.Split.Quote.LimitFrame

/-! [observed] Scan-line x9 is loaded from one end home, then preserved
until the next explicit reload. Its stores write x9, except caller word 704.
-- @ref LLP 0002.003#34-producers — validate the numeric limit's entire physical footprint.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def limitRegion (i : Nat) : Bool := decide (3202 ≤ i ∧ i < 4359) &&
  !([3248,3249,3322,3323,3407,3408,3409,3410,3639,3640,3762,3763,3877,3878,3936,3937].contains i)
def limitLoad (instruction : Instr) : Bool := decide (instruction = .memory true .x 9 6 (.offset 0x43c0))
def limitStore (instruction : Instr) : Bool := decide (instruction = .memory false .x 9 6 (.offset 0x43c0))

def limitPointCheck (i : Nat) : Bool :=
  (Dead.next i).all (fun j => !limitRegion j || limitLoad (Dead.code i) || (limitRegion i && preserves9 (Dead.code i))) &&
  (match Dead.code i with
    | .memory false size rt base (.offset off) =>
      base != 6 || (if off == 0x43c0 then i == 704 || (limitRegion i && limitStore (Dead.code i)) else
        decide (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904))
    | _ => true)

def limitChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => limitPointCheck (64*chunk+k)
theorem limit_chunks : ∀ chunk : Fin 69, limitChunk chunk.val = true := by decide +kernel
theorem limit_quote : limitRegion 3669 = true := by decide +kernel
theorem limit_entry : limitRegion 0 = false := by decide +kernel

theorem limit_point (i : Nat) (bound : i < 4359) : limitPointCheck i = true := by
  have chunks := limit_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  simpa only [show 64*(i/64)+i%64 = i by omega] using cell

theorem limit_predecessor (i j : Nat) (bound : i < 4359) (edge : j ∈ Dead.next i) (inside : limitRegion j = true) :
    limitLoad (Dead.code i) = true ∨ (limitRegion i = true ∧ preserves9 (Dead.code i) = true) := by
  have check := List.all_eq_true.mp (Bool.and_eq_true_iff.mp (limit_point i bound)).1 j edge
  simpa only [inside,Bool.not_true,Bool.false_or,Bool.or_eq_true,Bool.and_eq_true] using check

theorem limit_root_store : Dead.code 704 = .memory false .x 15 6 (.offset 0x43c0) := by decide +kernel

end SDscan.Split.Quote
