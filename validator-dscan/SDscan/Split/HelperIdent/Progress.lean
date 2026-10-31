import SDscan.Split.HelperIdent.Probe

/-! [inferred] LF padding prevents full-block progress past the logical input.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify the actual unguarded identifier backedge.
-/
namespace SDscan.Split.HelperIdent
open Validator Showcase ScanSpec
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem least_shift (keep : Nat → Bool) (start block distance : Nat)
    (localScan : LeastBoundary (fun i => keep (start+i)) 0 block distance) :
    LeastBoundary keep start (start+block) (start+distance) := by
  rcases localScan with ⟨lower,upper,before,stop⟩
  refine ⟨by omega,by omega,?_,?_⟩
  · intro i lo hi
    simpa [show start+(i-start) = i by omega] using before (i-start) (by omega) (by omega)
  · intro hi
    exact stop (by omega)

theorem zero_block_progress (memory : Mem) (source : Addr) (cursor n : Nat)
    (lower : cursor ≤ n) (lf : byteAt memory source n = 10)
    (zero : boundaryMask (fun i => identKeep memory source (cursor+i)) = 0) :
    cursor+16 ≤ n := by
  have all := (mask_zero_iff _).mp zero
  by_cases yes : cursor+16 ≤ n
  · exact yes
  have no : n < cursor+16 := by omega
  have i : n-cursor < 16 := by omega
  have keep := all (n-cursor) i
  rw [show cursor+(n-cursor) = n by omega,lf_stops memory source n lf] at keep
  contradiction

theorem hit_before_lf (memory : Mem) (source : Addr) (cursor n distance : Nat)
    (lower : cursor ≤ n) (lf : byteAt memory source n = 10)
    (before : ∀ i, i < distance → identKeep memory source (cursor+i) = true) :
    cursor+distance ≤ n := by
  by_cases yes : cursor+distance ≤ n
  · exact yes
  have no : n < cursor+distance := by omega
  have keep := before (n-cursor) (by omega)
  rw [show cursor+(n-cursor) = n by omega,lf_stops memory source n lf] at keep
  contradiction

theorem probe_progress (s : Arm64.State) (ready : Constants s) (n : Nat)
    (lower : (s.x 11).toNat ≤ n) (lf : byteAt s.mem (s.x 1) n = 10)
    (zero : (Lower.execList probe s).x 0 = 0) :
    (s.x 11).toNat+16 ≤ n := by
  apply zero_block_progress s.mem (s.x 1) (s.x 11).toNat n lower lf
  rw [←probe_mask s ready]
  exact zero

theorem probe_hit_bound (s : Arm64.State) (ready : Constants s) (n : Nat)
    (lower : (s.x 11).toNat ≤ n) (lf : byteAt s.mem (s.x 1) n = 10) :
    (s.x 11).toNat+(((Lower.execList probe s).x 0).ctz >>> 2).toNat ≤ n := by
  rw [probe_distance s ready]
  have spec := boundary_spec (fun i => identKeep s.mem (s.x 1) ((s.x 11).toNat+i)) 0 16 (by omega)
  exact hit_before_lf s.mem (s.x 1) (s.x 11).toNat n _ lower lf
    (fun i h => spec.2.2.1 i (by omega) h)

#print axioms zero_block_progress
#print axioms probe_hit_bound
end SDscan.Split.HelperIdent
