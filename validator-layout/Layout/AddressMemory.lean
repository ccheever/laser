import Layout.Ordinary

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] private saved-link cells require byte separation, including unaligned accesses.
namespace Layout.AddressUse
open Validator Arm64
open Lower.FragmentV1

def Window (base : Addr) (bytes : Nat) (addr : Addr) : Prop :=
  ∃ k, k < bytes ∧ addr = base+BitVec.ofNat 64 k

structure MemoryPolicy where
  keep : Addr → Prop
  slots : List Addr
  oldPool : Addr
  newPool : Addr
  poolBytes : Nat
  hidden : ∀ slot ∈ slots, ∀ addr, keep addr → ¬ Window slot 8 addr
  separate : ∀ a ∈ slots, ∀ b ∈ slots, a ≠ b →
    ∀ addr, Window a 8 addr → ¬ Window b 8 addr
  poolSeparate : ∀ slot ∈ slots, ∀ k, k < poolBytes →
    ¬ Window slot 8 (oldPool+BitVec.ofNat 64 k) ∧
    ¬ Window slot 8 (newPool+BitVec.ofNat 64 k)

def MemoryPolicy.Rel (p : MemoryPolicy) (resume : Addr → Addr → Prop) (old new : Mem) : Prop :=
  MemoryRelation.AgreeOn p.keep old new ∧
  (∀ slot ∈ p.slots, resume (old.readLE slot 8) (new.readLE slot 8)) ∧
  (∀ k, k < p.poolBytes → old (p.oldPool+BitVec.ofNat 64 k) = new (p.newPool+BitVec.ofNat 64 k))

theorem writeLE_frame (m : Mem) (base addr : Addr) (n : Nat) (v : BitVec (8*n))
    (outside : ¬ Window base n addr) : (m.writeLE base n v) addr = m addr := by
  induction n generalizing m base with
  | zero => rfl
  | succ n ih =>
    rw [Mem.writeLE, ih]
    · have neq : addr ≠ base := by
        intro eq
        apply outside
        exact ⟨0, by omega, by simpa using eq⟩
      simp [neq]
    · rintro ⟨k, hk, eq⟩
      apply outside
      refine ⟨k+1, by omega, ?_⟩
      simpa [BitVec.ofNat_add, BitVec.add_assoc, Nat.add_comm k 1] using eq

theorem readLE_frame (m : Mem) (base addr : Addr) (n bytes : Nat) (v : BitVec (8*n))
    (outside : ∀ k, k < bytes → ¬ Window base n (addr+BitVec.ofNat 64 k)) :
    (m.writeLE base n v).readLE addr bytes = m.readLE addr bytes := by
  apply Lower.readLE_congr
  intro k hk
  exact writeLE_frame m base _ n v (outside k hk)

theorem MemoryPolicy.save (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (old new : Mem) (related : p.Rel resume old new) (slot : Addr) (member : slot ∈ p.slots)
    (a b : Addr) (links : resume a b) :
    p.Rel resume (old.writeLE slot 8 a) (new.writeLE slot 8 b) := by
  refine ⟨?_, ?_, ?_⟩
  · intro addr kept
    rw [writeLE_frame _ _ _ _ _ (p.hidden slot member addr kept),
      writeLE_frame _ _ _ _ _ (p.hidden slot member addr kept)]
    exact related.1 addr kept
  · intro other otherMember
    by_cases same : other = slot
    · subst other
      rw [readLE_writeLE _ _ 8 _ (by decide), readLE_writeLE _ _ 8 _ (by decide)]
      exact links
    · have outside : ∀ k, k < 8 → ¬ Window slot 8 (other+BitVec.ofNat 64 k) := by
        intro k hk
        exact p.separate other otherMember slot member same _ ⟨k, hk, rfl⟩
      rw [readLE_frame _ _ _ _ _ _ outside, readLE_frame _ _ _ _ _ _ outside]
      exact related.2.1 other otherMember
  · intro k hk
    obtain ⟨left, right⟩ := p.poolSeparate slot member k hk
    rw [writeLE_frame _ _ _ _ _ left, writeLE_frame _ _ _ _ _ right]
    exact related.2.2 k hk

/-- The finite use checker cannot infer this fact from a scalar-equal base.
It must be supplied by a proved region/range invariant or a static frame rule. -/
def MemoryPolicy.StoreOutside (p : MemoryPolicy) (base : Addr) (n : Nat) : Prop :=
  (∀ slot ∈ p.slots, ∀ k, k < 8 → ¬ Window base n (slot+BitVec.ofNat 64 k)) ∧
  (∀ k, k < p.poolBytes →
    ¬ Window base n (p.oldPool+BitVec.ofNat 64 k) ∧
    ¬ Window base n (p.newPool+BitVec.ofNat 64 k))

theorem MemoryPolicy.store (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (old new : Mem) (related : p.Rel resume old new)
    (base : Addr) (n : Nat) (v : BitVec (8*n)) (outside : p.StoreOutside base n) :
    p.Rel resume (old.writeLE base n v) (new.writeLE base n v) := by
  refine ⟨MemoryRelation.store_equal _ _ _ _ _ _ related.1, ?_, ?_⟩
  · intro slot member
    rw [readLE_frame _ _ _ _ _ _ (outside.1 slot member),
      readLE_frame _ _ _ _ _ _ (outside.1 slot member)]
    exact related.2.1 slot member
  · intro k hk
    rw [writeLE_frame _ _ _ _ _ (outside.2 k hk).1,
      writeLE_frame _ _ _ _ _ (outside.2 k hk).2]
    exact related.2.2 k hk

theorem MemoryPolicy.load (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (old new : Mem) (related : p.Rel resume old new)
    (base : Addr) (n : Nat) (inside : ∀ k, k < n → p.keep (base+BitVec.ofNat 64 k)) :
    old.readLE base n = new.readLE base n :=
  MemoryRelation.read_eq _ _ _ _ _ related.1 inside

theorem MemoryPolicy.pool_load (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (old new : Mem) (related : p.Rel resume old new) (offset bytes : Nat)
    (inside : offset+bytes ≤ p.poolBytes) :
    old.readLE (p.oldPool+BitVec.ofNat 64 offset) bytes =
    new.readLE (p.newPool+BitVec.ofNat 64 offset) bytes := by
  apply MemoryRelation.pool_read
  intro k hk
  simpa [BitVec.ofNat_add, BitVec.add_assoc] using related.2.2 (offset+k) (by omega)

end Layout.AddressUse
