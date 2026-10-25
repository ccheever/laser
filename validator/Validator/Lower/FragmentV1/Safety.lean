import Validator.Lower.FragmentV1.Memory

/-!
[inferred] Access permissions and entry-region compatibility derive the frame
for immutable bytes, including every future instruction fetch.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — data safety preserves placed code and literal pools.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
open FragmentV1Machine
namespace Word

def CompatibleRegions (s : FragmentV1Machine.State) : Prop :=
  ∀ r ∈ s.entry.regions, ∀ t ∈ s.entry.regions, r ≠ t → r.Compatible t

theorem compatibleRegions_of_stateRel (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : StateRel p image a ir s) :
    CompatibleRegions s := by
  rw [CompatibleRegions, h.snapshot.2]
  exact h.entryContract.2.2.2.2.2.2.2.1

theorem store_access (i : Arm64.Instr) (s : Arm64.State) (base : Addr) (bytes : Nat)
    (h : (base, bytes) ∈ Arm64.Conformance.stores i s) :
    (⟨false, base, bytes⟩ : Lower.Access) ∈ Lower.accesses i s := by
  cases i <;> simp [Arm64.Conformance.stores] at h
  case memory load size rt rn mode =>
    cases load
    · simp only [Arm64.Conformance.stores, List.mem_singleton, Prod.mk.injEq] at h
      rcases h with ⟨rfl, rfl⟩
      simp [Lower.accesses]
    · simp [Arm64.Conformance.stores] at h
  case pair load w rt rt2 rn mode =>
    cases load
    · simpa [Arm64.Conformance.stores, Lower.accesses, Prod.mk.injEq] using h
    · simp [Arm64.Conformance.stores] at h

theorem disjoint_writable_readonly (r t : Showcase.FragmentV1.Region)
    (hc : r.Compatible t) (hr : r.writable = true) (_ht : t.writable = false) :
    r.Disjoint t := by
  rcases hc with h | h | h
  · exact h
  · simp [Region.ImagePool, hr] at h
  · simp [Region.ImagePool, hr] at h

theorem write_outside_immutable (s : FragmentV1Machine.State)
    (hc : CompatibleRegions s) (base : Addr) (bytes : Nat)
    (hs : AccessAllowed s ⟨false, base, bytes⟩)
    (r : Showcase.FragmentV1.Region) (hr : r ∈ s.entry.regions) (hw : r.writable = false)
    (addr : Addr) (ha : r.Contains addr) (k : Nat) (hk : k < bytes) :
    addr ≠ base+BitVec.ofNat 64 k := by
  dsimp [FragmentV1Machine.AccessAllowed] at hs
  obtain ⟨hn, t, ht, _, hl, hu, htwrite, _⟩ := hs
  have hne : t ≠ r := by intro he; subst t; simp [hw] at htwrite
  have hd := disjoint_writable_readonly t r (hc t ht r hr hne) htwrite hw
  intro he
  have heNat : addr.toNat = base.toNat+k := by
    rw [he, Lower.add_toNat base k (by omega)]
  dsimp [Showcase.FragmentV1.Region.Disjoint] at hd
  dsimp [Showcase.FragmentV1.Region.Contains] at ha
  omega

theorem exec_immutable (i : Arm64.Instr) (s : FragmentV1Machine.State)
    (hc : CompatibleRegions s)
    (hs : ∀ e ∈ Lower.accesses i s.machine, AccessAllowed s e) :
    Immutable s (exec i s) := by
  intro r hr hw addr ha
  apply Arm64.Conformance.exec_frame
  intro base bytes hb k hk
  exact write_outside_immutable s hc base bytes (hs _ (store_access i s.machine base bytes hb))
    r hr hw addr ha k hk

theorem execute_immutable (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hc : CompatibleRegions s) (hs : Safe is s) : Immutable s (execute is s) := by
  induction is generalizing s with
  | nil => intro r hr hw addr ha; rfl
  | cons i is ih =>
    have hfirst := exec_immutable i s hc hs.1
    have hrest := ih (exec i s) hc hs.2
    intro r hr hw addr ha
    exact (hrest r hr hw addr ha).trans (hfirst r hr hw addr ha)

theorem placed_of_memory_frame (words : List (BitVec 32)) (base : Addr) (m n : Mem)
    (hp : FragmentV1Machine.Placed words base m)
    (hf : ∀ j, j < words.length → ∀ k, k < 4 →
      n (base+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k) =
        m (base+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k)) :
    FragmentV1Machine.Placed words base n := by
  intro j hj
  rw [← hp j hj]
  exact Lower.readLE_congr n m _ 4 (hf j hj)

/-- Safety of every prefix suffices for immutable memory at completion. -/
theorem run_immutable (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hc : CompatibleRegions s) (hd : Decodes is s) (hs : Safe is s) :
    ∃ t, FragmentV1Machine.run is.length s = some t ∧ Immutable s t :=
  ⟨_, run_of_decodes is s hd, execute_immutable is s hc hs⟩

#print axioms exec_immutable
#print axioms execute_immutable
#print axioms run_immutable
end Word
end Validator.Lower.FragmentV1
