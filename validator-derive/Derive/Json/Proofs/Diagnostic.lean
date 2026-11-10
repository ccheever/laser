import Derive.Json.Cert
import Std.Tactic.BVDecide
import Lean.Elab.Time

/-! DIAGNOSTIC ONLY. Solver-trusted measurements; never imported by the
production proof or headline. These results do not belong to D1's proof record.
[observed] 2026-11-10 UTC: both close. Independent `lake env lean` processes
containing only the measured theorem and wrappers took O4 0.443 s, O5 0.596 s
(including startup). The complete file took 0.590 s. `#time` alone excludes
asynchronous proof checking and is not the wall-time measurement. -/
namespace Derive.Json.Proofs.Diagnostic
open Derive Derive.Json Derive.Json.Block Derive.Json.Cert Derive.Bulk
set_option maxHeartbeats 0

/-- The finite word encoding of the adjacent-lane scan equations. -/
private theorem scan_of_words (stepWord : Mask) (input : Mask) (enter : Bool)
    (hzero : stepWord.getLsbD 0 = enter)
    (hnext : stepWord >>> 1 = (input &&& ~~~stepWord) &&& (0x7FFFFFFFFFFFFFFF#64)) :
    PackedScan 64 (fun e x => x && !e) (input.getLsbD ·) enter stepWord := by
  refine ⟨fun _ => hzero, ?_⟩
  intro i hi
  have h := congrArg (fun m : Mask => m.getLsbD i) hnext
  simp only [BitVec.getLsbD_ushiftRight, BitVec.getLsbD_and, BitVec.getLsbD_not] at h
  have hm : (0x7FFFFFFFFFFFFFFF#64).getLsbD i = true := by
    change (~~~(1#64 <<< 63)).getLsbD i = true
    simp only [BitVec.getLsbD_not, BitVec.getLsbD_shiftLeft,
      show i < 64 by omega, show i < 63 by omega, decide_true, Bool.not_true,
      Bool.and_false, Bool.false_and, Bool.not_false, Bool.true_and]
  simpa only [hm, show i < 64 by omega, decide_true, Bool.true_and, Bool.and_true, Nat.add_comm 1 i] using h

#time theorem o4_bv_decide : O4_escape := by
  intro bs c
  have h :
      (escapes bs c).1.getLsbD 0 = c ∧
      ((escapes bs c).1 >>> 1 =
        (bs &&& ~~~(escapes bs c).1) &&& (0x7FFFFFFFFFFFFFFF#64)) ∧
      (escapes bs c).2 = (bs.getLsbD 63 && !(escapes bs c).1.getLsbD 63) := by
    simp only [escapes, oddBits]
    bv_decide
  exact ⟨scan_of_words _ _ _ h.1 h.2.1, h.2.2⟩

private theorem scan_xor_of_words (S q : Mask) (c : Bool)
    (hzero : S.getLsbD 0 = c)
    (hnext : S >>> 1 = (S ^^^ q) &&& (0x7FFFFFFFFFFFFFFF#64)) :
    PackedScan 64 (fun n x => n != x) (q.getLsbD ·) c S := by
  refine ⟨fun _ => hzero, ?_⟩
  intro i hi
  have h := congrArg (fun m : Mask => m.getLsbD i) hnext
  have hm : (0x7FFFFFFFFFFFFFFF#64).getLsbD i = true := by
    change (~~~(1#64 <<< 63)).getLsbD i = true
    simp only [BitVec.getLsbD_not, BitVec.getLsbD_shiftLeft,
      show i < 64 by omega, show i < 63 by omega, decide_true, Bool.not_true,
      Bool.and_false, Bool.false_and, Bool.not_false, Bool.true_and]
  simpa only [BitVec.getLsbD_ushiftRight, BitVec.getLsbD_and, BitVec.getLsbD_xor,
    hm, Bool.and_true, Nat.add_comm 1 i] using h

#time theorem o5_bv_decide : O5_prefixXor := by
  intro q c
  have h :
      (prefixXor q ^^^ fill c ^^^ q).getLsbD 0 = c ∧
      ((prefixXor q ^^^ fill c ^^^ q) >>> 1 =
        ((prefixXor q ^^^ fill c ^^^ q) ^^^ q) &&& (0x7FFFFFFFFFFFFFFF#64)) ∧
      (prefixXor q ^^^ fill c).getLsbD 63 =
        ((prefixXor q ^^^ fill c ^^^ q).getLsbD 63 != q.getLsbD 63) := by
    simp only [prefixXor, fill]
    bv_decide
  exact ⟨scan_xor_of_words _ _ _ h.1 h.2.1, h.2.2⟩

#print axioms o4_bv_decide
#print axioms o5_bv_decide
end Derive.Json.Proofs.Diagnostic
