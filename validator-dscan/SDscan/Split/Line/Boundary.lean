import SDscan.Split.Line.Mask

/-! [inferred] LF padding supplies a finite least boundary. No UTF-8 fact is
needed for a bytewise LF search.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the logical limit and the actual sentinel byte.
-/
namespace SDscan.Split.Line
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem least_lf (memory : Mem) (source : Addr) (start limit : Nat)
    (inside : start ≤ limit) (sentinel : ScanSpec.byteAt memory source limit = 10) :
    ∃ result, ScanSpec.LeastBoundary (ScanSpec.lineKeep memory source) start limit result ∧
      ScanSpec.byteAt memory source result = 10 := by
  induction remaining : limit-start generalizing start with
  | zero =>
    have equal : start = limit := by omega
    refine ⟨limit,⟨inside,Nat.le_refl _,?_,?_⟩,sentinel⟩
    · intro i lo hi; omega
    · intro h; omega
  | succ fuel ih =>
    by_cases hit : ScanSpec.byteAt memory source start = 10
    · refine ⟨start,⟨Nat.le_refl _,inside,?_,?_⟩,hit⟩
      · intro i lo hi; omega
      · intro _; simp only [ScanSpec.lineKeep,hit,bne_self_eq_false]
    · have advance : start+1 ≤ limit := by omega
      obtain ⟨result,least,found⟩ := ih (start+1) advance (by omega)
      refine ⟨result,⟨by have := least.1; omega,least.2.1,?_,least.2.2.2⟩,found⟩
      intro i lo hi
      by_cases same : i = start
      · subst i; exact bne_iff_ne.mpr hit
      · exact least.2.2.1 i (by omega) hi

theorem least_unique (keep : Nat → Bool) (start limit left right : Nat)
    (first : ScanSpec.LeastBoundary keep start limit left)
    (second : ScanSpec.LeastBoundary keep start limit right) : left = right := by
  rcases first with ⟨sl,ll,beforeLeft,atLeft⟩
  rcases second with ⟨sr,rl,beforeRight,atRight⟩
  by_cases different : left = right
  · exact different
  rcases Nat.lt_or_gt_of_ne different with less | greater
  · have before := beforeRight left sl less
    have boundary := atLeft (by omega)
    simp_all
  · have before := beforeLeft right sr greater
    have boundary := atRight (by omega)
    simp_all

theorem empty_progress (memory : Mem) (source : Addr) (start result : Nat)
    (hit : ScanSpec.byteAt memory source result = 10) (inside : start ≤ result)
    (empty : mask memory (source+BitVec.ofNat 64 start) = 0) : start+16 ≤ result := by
  by_cases beyond : start+16 ≤ result
  · exact beyond
  have bound : result-start < 16 := by omega
  have absent := (mask_zero memory (source+BitVec.ofNat 64 start)).mp empty (result-start) bound
  have address : source+BitVec.ofNat 64 start+BitVec.ofNat 64 (result-start) = source+BitVec.ofNat 64 result := by
    rw [BitVec.add_assoc,←BitVec.ofNat_add,Nat.add_sub_of_le inside]
  rw [address] at absent
  exact False.elim (absent hit)

theorem block_distance (memory : Mem) (source : Addr) (start limit result : Nat)
    (least : ScanSpec.LeastBoundary (ScanSpec.lineKeep memory source) start limit result)
    (hit : ScanSpec.byteAt memory source result = 10) (bound : result-start < 16) :
    mask memory (source+BitVec.ofNat 64 start) ≠ 0 ∧
    ((mask memory (source+BitVec.ofNat 64 start)).reverse.clz >>> 2).toNat = result-start := by
  have address : source+BitVec.ofNat 64 start+BitVec.ofNat 64 (result-start) = source+BitVec.ofNat 64 result := by
    rw [BitVec.add_assoc,←BitVec.ofNat_add,Nat.add_sub_of_le least.1]
  have exactHit : memory (source+BitVec.ofNat 64 start+BitVec.ofNat 64 (result-start)) = 10 := by
    rw [address]; exact hit
  refine ⟨mask_nonzero _ _ _ bound exactHit,mask_distance _ _ _ bound ?_ exactHit⟩
  intro i before
  have kept := least.2.2.1 (start+i) (by omega) (by omega)
  rw [ScanSpec.lineKeep,ScanSpec.byteAt,BitVec.ofNat_add,←BitVec.add_assoc] at kept
  exact bne_iff_ne.mp kept

theorem vector_load_bound (cursor limit : Nat) (inside : cursor ≤ limit) : cursor+16 ≤ limit+64 := by
  omega

#print axioms least_lf
#print axioms empty_progress
end SDscan.Split.Line
