import SDscan.Split.Line.Join

/-! [inferred] Small live-state update rules handle aliasing destinations.
They require equality only of the written value and carried live locations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — semantic update rules for the unchanged NEON context.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem read_vector_agree (keys : List Nat) (source target : Arm64.State) (same : Agree keys source target)
    (r : Reg) (member : vecKey r ∈ keys) : source.readV r = target.readV r :=
  same.2.2 ⟨r.toNat,r.isLt⟩ member

theorem agree_pc (keys : List Nat) (source target : Arm64.State) (same : Agree keys source target)
    (left right : Addr) : Agree keys {source with pc := left} {target with pc := right} := same

theorem write_vector_agree (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (d : Reg) (left right : BitVec 128) (value : left = right)
    (carry : ∀ key ∈ afterKeys, key ≠ vecKey d → key ∈ beforeKeys) :
    Agree afterKeys (source.writeV d left) (target.writeV d right) := by
  subst right
  refine ⟨?_,?_,?_⟩
  · intro r member
    apply same.1 r
    exact carry r.val member (by have := r.isLt; unfold vecKey; omega)
  · intro member
    apply same.2.1
    exact carry 32 member (by unfold vecKey; omega)
  · intro r member
    change (if r.val = d.toNat then left else source.v r) = (if r.val = d.toNat then left else target.v r)
    by_cases equal : r.val = d.toNat
    · simp only [equal,↓reduceIte]
    · simp only [equal,↓reduceIte]
      exact same.2.2 r (carry (64+r.val) member (by unfold vecKey; omega))

theorem write_gp_agree (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (d : Reg) (left right : Addr) (value : left = right)
    (carry : ∀ key ∈ afterKeys, key ∉ gpKey d → key ∈ beforeKeys) :
    Agree afterKeys (source.writeX d left false) (target.writeX d right false) := by
  subst right
  by_cases valid : d.toNat < 31
  · refine ⟨?_,?_,?_⟩
    · intro r member
      simp only [Arm64.State.writeX,valid,↓reduceDIte]
      by_cases equal : r.val = d.toNat
      · simp only [equal,↓reduceIte]
      · simp only [equal,↓reduceIte]
        exact same.1 r (carry r.val member (by simp [gpKey,valid,equal]))
    · intro member
      simp only [Arm64.State.writeX,valid,↓reduceDIte]
      change source.flags = target.flags
      exact same.2.1 (carry 32 member (by simp [gpKey,valid]; omega))
    · intro r member
      simp only [Arm64.State.writeX,valid,↓reduceDIte]
      change source.v r = target.v r
      exact same.2.2 r (carry (64+r.val) member (by simp [gpKey,valid]; omega))
  · have weaken : Agree afterKeys source target :=
      ⟨fun r member => same.1 r (carry r.val member (by simp [gpKey,valid])),
        fun member => same.2.1 (carry 32 member (by simp [gpKey,valid])),
        fun r member => same.2.2 r (carry (64+r.val) member (by simp [gpKey,valid]))⟩
    simpa only [Arm64.State.writeX,valid,↓reduceDIte,Bool.false_eq_true,↓reduceIte] using weaken

#print axioms write_vector_agree
#print axioms write_gp_agree
end SDscan.Split.Line
