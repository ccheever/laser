import Lz4W.Statement
import Validator.Lower.Placement

/-! [inferred] Capacity is the store boundary, including speculative suffixes.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — source and image survive destination stores.
-/
namespace Lz4W.Machine
open Validator

@[simp] theorem ptr_zero (a : Addr) : ptr a 0 = a := by simp [ptr]

@[simp] theorem ptr_ptr (a : Addr) (i j : Nat) : ptr (ptr a i) j = ptr a (i+j) := by
  simp [ptr, BitVec.ofNat_add, BitVec.add_assoc]

theorem ptr_toNat (a : Addr) (i : Nat) (h : a.toNat + i < 2^64) :
    (ptr a i).toNat = a.toNat + i := Lower.add_toNat a i h

theorem ptr_injective (a : Addr) {i j : Nat} (hi : i < 2^64) (hj : j < 2^64)
    (h : ptr a i = ptr a j) : i = j := by
  have he : BitVec.ofNat 64 i = BitVec.ofNat 64 j := (BitVec.add_right_inj a).mp h
  have he := congrArg BitVec.toNat he
  simpa only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hi, Nat.mod_eq_of_lt hj] using he

theorem contains_ptr (a : Addr) (n i : Nat) (hn : NoWrap a n) (hi : i < n) :
    Contains a n (ptr a i) := by
  unfold Contains
  rw [ptr_toNat a i (by unfold NoWrap at hn; omega)]
  omega

theorem contains_range (a : Addr) (n off count : Nat) (hn : NoWrap a n)
    (h : off + count ≤ n) : ∀ i, i < count → Contains a n (ptr (ptr a off) i) := by
  intro i hi
  rw [ptr_ptr]
  exact contains_ptr a n (off+i) hn (by omega)

theorem bytes_congr (m t : Mem) (a : Addr) (n : Nat)
    (h : ∀ i, i < n → t (ptr a i) = m (ptr a i)) : bytes t a n = bytes m a n := by
  unfold bytes
  congr 1
  apply Array.ext
  · simp
  · intro i hi hj
    simp only [Array.getElem_ofFn]
    rw [h i (by simpa using hi)]

theorem frame_refl (a : Args) (s : Arm64.State) : MemoryFrame a s s := by
  intro _ _; rfl

theorem frame_trans {a : Args} {s t u : Arm64.State}
    (h : MemoryFrame a s t) (g : MemoryFrame a t u) : MemoryFrame a s u := by
  intro p hp
  exact (g p hp).trans (h p hp)

theorem source_of_frame {a : Args} {s t : Arm64.State}
    (hn : NoWrap a.src a.n) (hd : Disjoint a.src a.n a.dst a.cap)
    (hf : MemoryFrame a s t) : bytes t.mem a.src a.n = bytes s.mem a.src a.n := by
  apply bytes_congr
  intro i hi
  exact hf _ (hd _ (contains_ptr _ _ _ hn hi))

theorem placed_of_frame {a : Args} {base : Addr} {s t : Arm64.State}
    (hn : NoWrap base 1000) (hd : Disjoint a.dst a.cap base 1000)
    (hp : Placed base s.mem) (hf : MemoryFrame a s t) : Placed base t.mem := by
  intro j
  rw [← hp j]
  apply Lower.readLE_congr
  intro i hi
  apply hf
  intro hout
  have hj : j.val < 250 := by have := j.isLt; simpa [Image.size_words] using this
  have hcode : Contains base 1000 (ptr (ptr base (4*j.val)) i) := by
    rw [ptr_ptr]
    exact contains_ptr base 1000 _ hn (by omega)
  exact hd _ hout hcode

/-- [inferred] The shape matches Conformance.stores, including both pair entries. -/
def StoresIn (a : Args) (i : Arm64.Instr) (s : Arm64.State) : Prop :=
  ∀ p n, (p,n) ∈ Arm64.Conformance.stores i s →
    ∀ k, k < n → Contains a.dst a.cap (ptr p k)

theorem exec_frame {a : Args} {i : Arm64.Instr} {s : Arm64.State}
    (h : StoresIn a i s) : MemoryFrame a s (Arm64.exec i s) := by
  intro p hp
  apply Arm64.Conformance.exec_frame
  intro q n hm k hk he
  apply hp
  rw [he]
  exact h q n hm k hk

theorem exec_preserves {readable writable : Addr → Prop} {a : Args}
    {base ret : Addr} {s t : Arm64.State}
    (entry : Entry readable writable a base ret s) (hf : MemoryFrame a s t)
    (i : Arm64.Instr) (hs : StoresIn a i t) :
    MemoryFrame a s (Arm64.exec i t) ∧
    bytes (Arm64.exec i t).mem a.src a.n = bytes s.mem a.src a.n ∧
    Placed base (Arm64.exec i t).mem := by
  have h := frame_trans hf (exec_frame hs)
  exact ⟨h, source_of_frame entry.srcNoWrap entry.dataDisjoint h,
    placed_of_frame entry.imageNoWrap entry.outputImageDisjoint entry.placed h⟩

/-- [inferred] A path supplies the destination bounds of each actual store. -/
def RunStoresIn (a : Args) (s : Arm64.State) (k : Nat) : Prop :=
  ∀ j, j < k → ∀ t, Arm64.run j s = some t →
    ∀ i, Arm64.decode (t.mem.readLE t.pc 4) = some i → StoresIn a i t

theorem run_frame {a : Args} {s t : Arm64.State} {k : Nat}
    (hr : Arm64.run k s = some t) (hs : RunStoresIn a s k) : MemoryFrame a s t := by
  induction k generalizing s with
  | zero => cases hr; exact frame_refl _ _
  | succ k ih =>
    cases hd : Arm64.decode (s.mem.readLE s.pc 4) with
    | none => simp [Arm64.run, Arm64.step, hd] at hr
    | some i =>
      have hstep : Arm64.step s = some (Arm64.exec i s) := by simp [Arm64.step, hd]
      have hrun : Arm64.run k (Arm64.exec i s) = some t := by
        simpa [Arm64.run, hstep] using hr
      apply frame_trans (exec_frame (hs 0 (by omega) s rfl i hd))
      apply ih hrun
      intro j hj u hu instr hdecode
      apply hs (j+1) (by omega) u
      · simpa [Arm64.run, hstep] using hu
      · exact hdecode

end Lz4W.Machine
