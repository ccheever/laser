import SDscan.Split.Quote.Join
import SDscan.Split.Quote.Boundary

/-! [inferred] Compose the actual classification, nonzero branch and hit
instructions. The least-boundary result determines the cursor and delimiter.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect the least hit to the physical continuation.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem mask_distance_value (v : V128) :
    ((mask v).reverse.clz >>> 2) = BitVec.ofNat 64 (blockBoundary v) := by
  apply BitVec.eq_of_toNat_eq
  rw [blockBoundary_distance,BitVec.toNat_ofNat,Nat.mod_eq_of_lt]
  have bound := (blockBoundary_spec v).1
  omega

 theorem nonzero_branch (s : Arm64.State) (nonzero : s.x 0 ≠ 0#64) :
    Arm64.exec (vector 4407) s = {s with pc := s.pc+20} := by
  change Arm64.exec (.compareBranch .x64 true 0 20) s = _
  simp [Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,nonzero]

 theorem classify_hit (s : Arm64.State)
    (quote : s.v 1 = splat 34) (escape : s.v 2 = splat 92) (lf : s.v 3 = splat 10)
    (hitBound : blockBoundary (s.mem.readLE (s.x 1+s.x 11) 16) < 16)
    (inside : s.x 11+BitVec.ofNat 64 (blockBoundary (s.mem.readLE (s.x 1+s.x 11) 16)) < s.x 9) :
    execList (classify++[vector 4407]++hit) s =
      joined {execList classify s with pc := s.pc+56}
        (BitVec.ofNat 64 (blockBoundary (s.mem.readLE (s.x 1+s.x 11) 16))) := by
  let v := s.mem.readLE (s.x 1+s.x 11) 16
  have frame := classify_frame s
  have nonzero : mask v ≠ 0#64 := by
    intro zero
    have eq := (blockBoundary_zero v).mp zero
    change blockBoundary v < 16 at hitBound
    omega
  have value := classify_mask s quote escape lf
  change (execList classify s).x 0 = mask v at value
  have middle := nonzero_branch (execList classify s) (by rw [value]; exact nonzero)
  have middlePC : (execList classify s).pc+20 = s.pc+56 := by
    rw [frame.2.2.2.1]
    bv_omega
  rw [execList_append,execList_append,execList_cons,execList_nil,middle,middlePC]
  have cursor := frame.2.2.2.2.1 11 (by decide) (by decide)
  have limit := frame.2.2.2.2.1 9 (by decide) (by decide)
  rw [hit_join]
  · rw [show ({execList classify s with pc := s.pc+56} : Arm64.State).x 0 = mask v from value,
      mask_distance_value]
  · simpa only [value,mask_distance_value,cursor,limit] using inside

#print axioms classify_hit
end SDscan.Split.Quote
