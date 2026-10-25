import Validator.Lower.FragmentV1.Execution

/-!
[inferred] Byte-level facts shared by home, public-field and saved-link stores.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ghosts initialize exactly the bytes actually stored.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
open FragmentV1Machine

theorem address_ne_successor (a : Addr) (k : Nat) (hk : k+1 < 2^64) :
    a ≠ (a+1) + BitVec.ofNat 64 k := by
  intro he
  have he' : a + (0 : Addr) = a + BitVec.ofNat 64 (k+1) := by
    calc
      a + 0 = a := by simp
      _ = (a+1) + BitVec.ofNat 64 k := he
      _ = a + BitVec.ofNat 64 (k+1) := by
        rw [BitVec.ofNat_add, BitVec.add_assoc, BitVec.add_comm 1]
        simp
  have hz := congrArg BitVec.toNat ((BitVec.add_right_inj a).mp he')
  change 0 = (k+1) % 2^64 at hz
  rw [Nat.mod_eq_of_lt hk] at hz
  omega

/-- No alignment assumption: the pinned model permits unaligned Normal memory. -/
theorem readLE_writeLE (m : Mem) (a : Addr) (n : Nat) (v : BitVec (8*n))
    (hn : n ≤ 2^64) : (m.writeLE a n v).readLE a n = v := by
  induction n generalizing m a with
  | zero =>
    apply BitVec.eq_of_toNat_eq
    have hv := v.isLt
    change v.toNat < 1 at hv
    simp only [Mem.readLE, BitVec.toNat_zero]
    omega
  | succ n ih =>
    rw [Mem.writeLE, Mem.readLE, ih _ _ _ (by omega)]
    have hf : (Mem.writeLE (fun x => if x = a then v.extractLsb' 0 8 else m x)
        (a+1) n (v.extractLsb' 8 (8*n))) a = v.extractLsb' 0 8 := by
      rw [Showcase.writeLE_frame]
      · simp
      · intro k hk
        exact address_ne_successor a k (by omega)
    rw [hf]
    have he := BitVec.extractLsb'_append_extractLsb' (x := v.cast (by omega))
      (w := 8*n) (len := 8)
    simpa using congrArg (fun x => x.cast (by omega : 8*n+8 = 8*(n+1))) he

theorem readLE_writeLE_frame (m : Mem) (a b : Addr) (n k : Nat)
    (v : BitVec (8*n))
    (h : ∀ i, i < k → ∀ j, j < n → b + BitVec.ofNat 64 i ≠ a + BitVec.ofNat 64 j) :
    (m.writeLE a n v).readLE b k = m.readLE b k := by
  apply Lower.readLE_congr
  intro i hi
  exact Showcase.writeLE_frame m a _ n v (h i hi)

theorem written_iff (i : Arm64.Instr) (s : Arm64.State) (addr : Addr) :
    written i s addr = true ↔
      ∃ base bytes, (base, bytes) ∈ Arm64.Conformance.stores i s ∧
        ∃ k, k < bytes ∧ addr = base + BitVec.ofNat 64 k := by
  simp [written, List.any_eq_true, List.mem_range, Prod.exists, beq_iff_eq]

theorem exec_initialized_iff (i : Arm64.Instr) (s : FragmentV1Machine.State) (addr : Addr) :
    (Word.exec i s).initialized addr = true ↔ s.initialized addr = true ∨
      ∃ base bytes, (base, bytes) ∈ Arm64.Conformance.stores i s.machine ∧
        ∃ k, k < bytes ∧ addr = base + BitVec.ofNat 64 k := by
  simp only [Word.exec, Bool.or_eq_true, written_iff]

theorem exec_initialized_outside (i : Arm64.Instr) (s : FragmentV1Machine.State) (addr : Addr)
    (h : ∀ base bytes, (base, bytes) ∈ Arm64.Conformance.stores i s.machine →
      ∀ k, k < bytes → addr ≠ base + BitVec.ofNat 64 k) :
    (Word.exec i s).initialized addr = s.initialized addr := by
  have hw : written i s.machine addr = false := by
    apply Bool.eq_false_iff.mpr
    intro he
    rw [written_iff] at he
    obtain ⟨base, bytes, hb, k, hk, he⟩ := he
    exact h base bytes hb k hk he
  simp [Word.exec, hw]

/-- Written bytes initialize even when the caller's entire frame was uninitialized. -/
theorem store_initializes (s : FragmentV1Machine.State) (size : Arm64.Size)
    (src base : Arm64.Reg) (off : Addr) (k : Nat) (hk : k < size.bytes) :
    (Word.exec (.memory false size src base (.offset off)) s).initialized
      ((Arm64.address s.machine base (.offset off)).1 + BitVec.ofNat 64 k) = true := by
  apply (exec_initialized_iff _ _ _).mpr
  right
  exact ⟨_, size.bytes, by simp [Arm64.Conformance.stores], k, hk, rfl⟩

theorem load_initialization (s : FragmentV1Machine.State) (size : Arm64.Size)
    (dst base : Arm64.Reg) (mode : Arm64.Address) :
    (Word.exec (.memory true size dst base mode) s).initialized = s.initialized := by
  funext addr
  simp [Word.exec, written, Arm64.Conformance.stores]

theorem store_slotInitialized (s : FragmentV1Machine.State) (src base : Arm64.Reg)
    (off : Addr) :
    SlotInitialized (Word.exec (.memory false .x src base (.offset off)) s)
      (Arm64.address s.machine base (.offset off)).1 := by
  intro k hk
  exact store_initializes s .x src base off k hk

theorem store_ghost_matches_ir (s : FragmentV1Machine.State) (ir : Showcase.FragmentV1.State)
    (size : Arm64.Size) (src base : Arm64.Reg) (off : Addr)
    (a : Addr) (ha : (Arm64.address s.machine base (.offset off)).1 = a)
    (hn : a.toNat + size.bytes ≤ 2^64)
    (hi : s.initialized = ir.initialized) :
    (Word.exec (.memory false size src base (.offset off)) s).initialized =
      (ir.markInitialized a size.bytes).initialized := by
  funext addr
  apply Bool.eq_iff_iff.mpr
  have hw : written (.memory false size src base (.offset off)) s.machine addr = true ↔
      ∃ k, k < size.bytes ∧ addr = a + BitVec.ofNat 64 k := by
    simp [written, Arm64.Conformance.stores, ha, List.any_eq_true, List.mem_range, beq_iff_eq]
  simp only [Word.exec, Bool.or_eq_true, hw, Showcase.FragmentV1.State.markInitialized,
    Bool.and_eq_true, decide_eq_true_eq, hi]
  constructor
  · rintro (h | ⟨k, hk, he⟩)
    · exact Or.inr h
    · left
      subst addr
      rw [Lower.add_toNat a k (by omega)]
      omega
  · rintro (⟨hl, hu⟩ | h)
    · right
      refine ⟨addr.toNat - a.toNat, by omega, ?_⟩
      apply BitVec.eq_of_toNat_eq
      rw [Lower.add_toNat a _ (by omega)]
      omega
    · exact Or.inl h

#print axioms readLE_writeLE
#print axioms store_slotInitialized
#print axioms store_ghost_matches_ir
end Validator.Lower.FragmentV1
