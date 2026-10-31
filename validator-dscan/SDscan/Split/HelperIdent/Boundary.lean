import SDscan.ScanSpec

/-! [inferred] Least-boundary and block-progress facts used by this helper row.
-- @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — connect mask distance to a bounded identifier scan.
-/
namespace SDscan.Split.HelperIdent
open Validator Showcase ScanSpec
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem boundary_spec (keep : Nat → Bool) (start limit : Nat) (ordered : start ≤ limit) :
    LeastBoundary keep start limit (boundary keep start limit) := by
  let xs := List.range (limit-start)
  let p := fun i => !(keep (start+i))
  have length : (xs.findIdx p) ≤ limit-start := by
    simpa [xs] using (List.findIdx_le_length (p := p) (xs := xs))
  have result : boundary keep start limit = start+xs.findIdx p := by
    unfold boundary
    rw [List.takeWhile_eq_take_findIdx_not,List.length_take]
    rw [Nat.min_eq_left (by simpa [xs] using length)]
  rw [result]
  refine ⟨by omega,by omega,?_,?_⟩
  · intro i lower upper
    have localBound : i-start < xs.findIdx p := by omega
    have h := List.not_of_lt_findIdx (p := p) localBound
    have indexBound : i-start < limit-start := by omega
    simpa [xs,p,List.getElem_range,show start+(i-start) = i by omega] using h
  · intro upper
    have h := List.findIdx_getElem (p := p) (xs := xs)
      (w := by simpa [xs] using (show xs.findIdx p < limit-start by omega))
    simpa [xs,p,List.getElem_range] using h

theorem least_unique {keep : Nat → Bool} {start limit left right : Nat}
    (a : LeastBoundary keep start limit left) (b : LeastBoundary keep start limit right) : left = right := by
  rcases a with ⟨al,au,ab,ae⟩
  rcases b with ⟨bl,bu,bb,be⟩
  by_cases h : left < right
  · have one := bb left al h
    have zero := ae (by omega)
    simp_all
  · by_cases h' : right < left
    · have one := ab right bl h'
      have zero := be (by omega)
      simp_all
    · omega

theorem least_clamp {keep : Nat → Bool} {start bound last limit : Nat}
    (scan : LeastBoundary keep start bound last) (ordered : start ≤ limit) (within : limit ≤ bound) :
    LeastBoundary keep start limit (min last limit) := by
  have lower := scan.1
  refine ⟨by omega,by omega,?_,?_⟩
  · intro i lower upper
    exact scan.2.2.1 i lower (by omega)
  · intro below
    have same : min last limit = last := by omega
    rw [same]
    exact scan.2.2.2 (by omega)

theorem least_block {keep : Nat → Bool} {start limit result : Nat}
    (before : ∀ i, i < 16 → keep (start+i) = true)
    (rest : LeastBoundary keep (start+16) limit result) :
    LeastBoundary keep start limit result := by
  refine ⟨by have := rest.1; omega,rest.2.1,?_,rest.2.2.2⟩
  intro i lower upper
  by_cases first : i < start+16
  · simpa [show start+(i-start) = i by omega] using before (i-start) (by omega)
  · exact rest.2.2.1 i (by omega) upper

theorem lf_stops (memory : Mem) (source : Addr) (index : Nat)
    (lf : byteAt memory source index = 10) : identKeep memory source index = false := by
  simp [identKeep,lf,Spec.continues,Spec.letter]

theorem mask_eq (v : V128) (keep : Nat → Bool)
    (lanes : ∀ i, i < 16 → lane v i = truthByte (keep i)) :
    ~~~(shrn4 v) = boundaryMask keep := by
  rw [shrn_truth v keep lanes]
  apply BitVec.eq_of_getLsbD_eq
  intro j hj
  rw [BitVec.getLsbD_not,pack_bits 4 16 (by decide) _ j hj,boundaryMask_bits keep j hj]
  have small : j%4 < 4 := Nat.mod_lt _ (by decide)
  have ones : (15#4).getLsbD (j%4) = true := by
    change (BitVec.allOnes 4).getLsbD (j%4) = true
    simp only [BitVec.getLsbD_allOnes,small,decide_true]
  cases keep (j/4) <;> simp only [Bool.false_eq_true, ↓reduceIte, BitVec.getLsbD_zero,
    ones, Bool.not_false, Bool.not_true, hj, decide_true, Bool.true_and]

theorem mask_zero_iff (keep : Nat → Bool) :
    boundaryMask keep = 0 ↔ ∀ i, i < 16 → keep i = true := by
  constructor
  · intro zero i hi
    have bit := boundaryMask_bits keep (4*i) (by omega)
    rw [zero] at bit
    simpa using bit.symm
  · intro all
    apply BitVec.eq_of_getLsbD_eq
    intro j hj
    rw [boundaryMask_bits keep j hj,all (j/4) (by omega)]
    simp

theorem mask_boundary (keep : Nat → Bool) :
    ((boundaryMask keep).ctz >>> 2).toNat = boundary keep 0 16 := by
  have spec := boundary_spec keep 0 16 (by omega)
  exact mask_distance keep _ spec.2.1 (fun i h => spec.2.2.1 i (by omega) h) spec.2.2.2

#print axioms boundary_spec
#print axioms mask_eq
#print axioms mask_boundary
end SDscan.Split.HelperIdent
