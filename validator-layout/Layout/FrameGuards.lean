import Layout.AddressMemory

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] discharge fixed-frame alias guards with finite byte intervals, not register names alone.
namespace Layout.AddressUse
open Validator Arm64

structure FrameSpec where
  bytes : Nat
  slots : List Nat
  deriving Repr, DecidableEq

def FrameSpec.check (f : FrameSpec) : Bool :=
  f.slots.all (fun off => off+8 ≤ f.bytes) &&
  decide (f.slots.Pairwise (fun a b => a+8 ≤ b ∨ b+8 ≤ a))

def FrameSpec.access (f : FrameSpec) (off bytes : Nat) : Bool :=
  off+bytes ≤ f.bytes && f.slots.all (fun slot => off+bytes ≤ slot || slot+8 ≤ off)

/-- One-time placement facts. `public` means that nonslot frame bytes belong
to the compared memory; `pools` is ordinary entry-region disjointness. Neither
asserts a per-instruction footprint or an evolving register/dataflow invariant. -/
structure FramePlacement (p : MemoryPolicy) (f : FrameSpec) (frame : Addr) : Prop where
  noWrap : frame.toNat+f.bytes ≤ 2^64
  slots : p.slots = f.slots.map (fun off => frame+BitVec.ofNat 64 off)
  compared : ∀ n, n < f.bytes → (∀ slot ∈ f.slots, n < slot ∨ slot+8 ≤ n) →
    p.keep (frame+BitVec.ofNat 64 n)
  pools : ∀ n, n < f.bytes → ∀ k, k < p.poolBytes →
    frame+BitVec.ofNat 64 n ≠ p.oldPool+BitVec.ofNat 64 k ∧
    frame+BitVec.ofNat 64 n ≠ p.newPool+BitVec.ofNat 64 k

theorem FrameSpec.access_bounds (f : FrameSpec) (off bytes : Nat)
    (checked : f.access off bytes = true) :
    off+bytes ≤ f.bytes ∧ ∀ slot ∈ f.slots, off+bytes ≤ slot ∨ slot+8 ≤ off := by
  simp only [FrameSpec.access, Bool.and_eq_true, decide_eq_true_eq] at checked
  refine ⟨checked.1, ?_⟩
  intro slot member
  have check := List.all_eq_true.mp checked.2 slot member
  simpa only [Bool.or_eq_true, decide_eq_true_eq] using check

theorem coordinate_toNat (frame : Addr) (n : Nat) (bound : frame.toNat+n < 2^64) :
    (frame+BitVec.ofNat 64 n).toNat = frame.toNat+n := by
  have small : n < 2^64 := by omega
  simp only [BitVec.toNat_add, BitVec.toNat_ofNat, Nat.mod_eq_of_lt small,
    Nat.mod_eq_of_lt bound]

theorem FramePlacement.coordinate_injective (p : MemoryPolicy) (f : FrameSpec) (frame : Addr)
    (placed : FramePlacement p f frame) (a b : Nat) (ha : a < f.bytes) (hb : b < f.bytes)
    (eq : frame+BitVec.ofNat 64 a = frame+BitVec.ofNat 64 b) : a = b := by
  have nums := congrArg BitVec.toNat eq
  rw [coordinate_toNat frame a (by have := placed.noWrap; omega),
    coordinate_toNat frame b (by have := placed.noWrap; omega)] at nums
  omega

theorem FramePlacement.load_guard (p : MemoryPolicy) (f : FrameSpec) (frame : Addr)
    (placed : FramePlacement p f frame) (off bytes : Nat) (checked : f.access off bytes = true) :
    ∀ k, k < bytes → p.keep (frame+BitVec.ofNat 64 off+BitVec.ofNat 64 k) := by
  obtain ⟨bound, separate⟩ := f.access_bounds off bytes checked
  intro k hk
  rw [BitVec.add_assoc, ← BitVec.ofNat_add]
  apply placed.compared (off+k) (by omega)
  intro slot member
  have disjoint := separate slot member
  omega

theorem FramePlacement.store_guard (p : MemoryPolicy) (f : FrameSpec) (frame : Addr)
    (placed : FramePlacement p f frame) (valid : f.check = true)
    (off bytes : Nat) (checked : f.access off bytes = true) :
    p.StoreOutside (frame+BitVec.ofNat 64 off) bytes := by
  obtain ⟨bound, separate⟩ := f.access_bounds off bytes checked
  have slotBounds : ∀ slot ∈ f.slots, slot+8 ≤ f.bytes := by
    simp only [FrameSpec.check, Bool.and_eq_true] at valid
    intro slot member
    exact of_decide_eq_true (List.all_eq_true.mp valid.1 slot member)
  constructor
  · intro slot member k hk
    rw [placed.slots] at member
    obtain ⟨slotOff, slotMember, rfl⟩ := List.mem_map.mp member
    rintro ⟨j, hj, eq⟩
    have coords : frame+BitVec.ofNat 64 (slotOff+k) = frame+BitVec.ofNat 64 (off+j) := by
      simpa [BitVec.ofNat_add, BitVec.add_assoc] using eq
    have same := placed.coordinate_injective p f frame (slotOff+k) (off+j)
      (by have := slotBounds slotOff slotMember; omega) (by omega) coords
    have gap := separate slotOff slotMember
    omega
  · intro k hk
    constructor
    · rintro ⟨j, hj, eq⟩
      have neq := (placed.pools (off+j) (by omega) k hk).1
      apply neq
      simpa [BitVec.ofNat_add, BitVec.add_assoc] using eq.symm
    · rintro ⟨j, hj, eq⟩
      have neq := (placed.pools (off+j) (by omega) k hk).2
      apply neq
      simpa [BitVec.ofNat_add, BitVec.add_assoc] using eq.symm

theorem FramePlacement.slot_member (p : MemoryPolicy) (f : FrameSpec) (frame : Addr)
    (placed : FramePlacement p f frame) (off : Nat) (member : off ∈ f.slots) :
    frame+BitVec.ofNat 64 off ∈ p.slots := by
  rw [placed.slots]
  exact List.mem_map.mpr ⟨off, member, rfl⟩

end Layout.AddressUse
