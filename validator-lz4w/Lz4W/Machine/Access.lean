import Lz4W.Machine.Memory

/-! [inferred] Byte ranges discharge the frozen accesses predicate directly.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — no padding or destination slack.
-/
namespace Lz4W.Machine
open Validator Arm64

@[simp] theorem accesses_memory (s : State) (load : Bool) (size : Size)
    (rt rn : Reg) (mode : Address) :
    accesses (.memory load size rt rn mode) s =
      [⟨load, (address s rn mode).1, size.bytes⟩] := rfl

@[simp] theorem accesses_pair (s : State) (load : Bool) (w : Width)
    (rt rt2 rn : Reg) (mode : Address) :
    accesses (.pair load w rt rt2 rn mode) s =
      [⟨load, (address s rn mode).1, w.bits/8⟩,
       ⟨load, ptr (address s rn mode).1 (w.bits/8), w.bits/8⟩] := rfl

@[simp] theorem stores_memory (s : State) (size : Size) (rt rn : Reg) (mode : Address) :
    Conformance.stores (.memory false size rt rn mode) s =
      [((address s rn mode).1, size.bytes)] := rfl

@[simp] theorem stores_pair (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address) :
    Conformance.stores (.pair false w rt rt2 rn mode) s =
      [((address s rn mode).1, w.bits/8),
       (ptr (address s rn mode).1 (w.bits/8), w.bits/8)] := rfl

theorem access_memory_iff (a : Args) (s : State) (load : Bool) (size : Size)
    (rt rn : Reg) (mode : Address) :
    AccessSafe a (.memory load size rt rn mode) s ↔
      ∀ j, j < size.bytes →
        if load then Contains a.src a.n (ptr (address s rn mode).1 j) ∨
          Contains a.dst a.cap (ptr (address s rn mode).1 j)
        else Contains a.dst a.cap (ptr (address s rn mode).1 j) := by
  simp [AccessSafe, accesses]

theorem access_pair_iff (a : Args) (s : State) (load : Bool) (w : Width)
    (rt rt2 rn : Reg) (mode : Address) :
    AccessSafe a (.pair load w rt rt2 rn mode) s ↔
      (∀ j, j < w.bits/8 →
        if load then Contains a.src a.n (ptr (address s rn mode).1 j) ∨
          Contains a.dst a.cap (ptr (address s rn mode).1 j)
        else Contains a.dst a.cap (ptr (address s rn mode).1 j)) ∧
      (∀ j, j < w.bits/8 →
        if load then Contains a.src a.n (ptr (address s rn mode).1 (w.bits/8+j)) ∨
          Contains a.dst a.cap (ptr (address s rn mode).1 (w.bits/8+j))
        else Contains a.dst a.cap (ptr (address s rn mode).1 (w.bits/8+j))) := by
  simp [AccessSafe, accesses, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

theorem access_none {a : Args} {s : State} {i : Instr} (h : accesses i s = []) :
    AccessSafe a i s := by simp [AccessSafe, h]

theorem access_load_source (a : Args) (s : State) (size : Size) (rt rn : Reg)
    (mode : Address) (off : Nat) (ha : (address s rn mode).1 = ptr a.src off)
    (hn : NoWrap a.src a.n) (hb : off + size.bytes ≤ a.n) :
    AccessSafe a (.memory true size rt rn mode) s := by
  rw [access_memory_iff]
  intro j hj
  simp only [ite_true]
  left
  rw [ha]
  exact contains_range _ _ _ _ hn hb j hj

theorem access_memory_dst (a : Args) (s : State) (load : Bool) (size : Size) (rt rn : Reg)
    (mode : Address) (off : Nat) (ha : (address s rn mode).1 = ptr a.dst off)
    (hn : NoWrap a.dst a.cap) (hb : off + size.bytes ≤ a.cap) :
    AccessSafe a (.memory load size rt rn mode) s := by
  rw [access_memory_iff]
  intro j hj
  have h : Contains a.dst a.cap (ptr (address s rn mode).1 j) := by
    rw [ha]
    exact contains_range _ _ _ _ hn hb j hj
  cases load <;> simp [h]

theorem access_pair_source (a : Args) (s : State) (w : Width) (rt rt2 rn : Reg)
    (mode : Address) (off : Nat) (ha : (address s rn mode).1 = ptr a.src off)
    (hn : NoWrap a.src a.n) (hb : off + 2*(w.bits/8) ≤ a.n) :
    AccessSafe a (.pair true w rt rt2 rn mode) s := by
  rw [access_pair_iff]
  constructor <;> intro j hj <;> simp only [ite_true] <;> left
  · rw [ha]
    exact contains_range _ _ _ _ hn hb j (by omega)
  · rw [ha]
    exact contains_range _ _ _ _ hn hb (w.bits/8+j) (by omega)

theorem access_pair_dst (a : Args) (s : State) (load : Bool) (w : Width) (rt rt2 rn : Reg)
    (mode : Address) (off : Nat) (ha : (address s rn mode).1 = ptr a.dst off)
    (hn : NoWrap a.dst a.cap) (hb : off + 2*(w.bits/8) ≤ a.cap) :
    AccessSafe a (.pair load w rt rt2 rn mode) s := by
  rw [access_pair_iff]
  have h : ∀ j, j < 2*(w.bits/8) → Contains a.dst a.cap (ptr (address s rn mode).1 j) := by
    intro j hj
    rw [ha]
    exact contains_range _ _ _ _ hn hb j hj
  constructor <;> intro j hj
  · have := h j (by omega); cases load <;> simp_all
  · have := h (w.bits/8+j) (by omega); cases load <;> simp_all

theorem storesIn_of_accessSafe {a : Args} {i : Instr} {s : State}
    (h : AccessSafe a i s) : StoresIn a i s := by
  cases i <;> simp_all [StoresIn, Conformance.stores, AccessSafe, accesses]
  case memory load size rt rn mode =>
    cases load <;> simp_all
  case pair load w rt rt2 rn mode =>
    cases load <;> simp_all
    intro p n hp k hk
    rcases hp with ⟨rfl,rfl⟩ | ⟨rfl,rfl⟩
    · exact h.1 k hk
    · exact h.2 k hk

theorem runStoresIn_of_safeRun {a : Args} {base ret : Addr} {s : State} {k : Nat}
    (h : SafeRun a base ret s k) : RunStoresIn a s k := by
  intro j hj t ht i hi
  obtain ⟨_, _, _, instr, hd, _, _, ha⟩ := h j hj t ht
  have : i = instr := Option.some.inj (hi.symm.trans hd)
  subst i
  exact storesIn_of_accessSafe ha

end Lz4W.Machine
