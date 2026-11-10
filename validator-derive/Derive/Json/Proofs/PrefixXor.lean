import Derive.Json.Proofs.Cheap

-- @ref LLP 0006.043#33-the-certificate-a-small-object-to-find-finite-obligations-to-check — frozen D1 obligations

namespace Derive.Json.Proofs
open Derive Derive.Json Derive.Json.Block Derive.Json.Cert Derive.Bulk
set_option maxRecDepth 4096
set_option maxHeartbeats 4000000

private theorem xor_left_comm (a b c : Mask) : a ^^^ (b ^^^ c) = b ^^^ (a ^^^ c) := by
  rw [← BitVec.xor_assoc, BitVec.xor_comm a b, BitVec.xor_assoc]

private theorem xor_self_cancel (a b : Mask) : a ^^^ (a ^^^ b) = b := by
  rw [← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor]

private def xstep (q : Mask) (n : Nat) : Mask := q ^^^ (q <<< n)

private theorem xstep_comm (q : Mask) (m n : Nat) :
    xstep (xstep q m) n = xstep (xstep q n) m := by
  simp only [xstep, BitVec.shiftLeft_xor_distrib, ← BitVec.shiftLeft_add]
  rw [Nat.add_comm m n]
  simp [BitVec.xor_assoc, xor_left_comm]

private theorem xstep_twice (q : Mask) (n : Nat) :
    xstep (xstep q n) n = xstep q (n + n) := by
  simp only [xstep, BitVec.shiftLeft_xor_distrib, ← BitVec.shiftLeft_add]
  simp [BitVec.xor_assoc, xor_self_cancel]

-- Commute the one-bit step through the six stages, then cancel each doubled stage.
theorem prefixXor_telescopes (q : Mask) : prefixXor q ^^^ (prefixXor q <<< 1) = q := by
  change xstep (xstep (xstep (xstep (xstep (xstep (xstep q 1) 2) 4) 8) 16) 32) 1 = q
  rw [xstep_comm _ 32 1, xstep_comm _ 16 1, xstep_comm _ 8 1,
    xstep_comm _ 4 1, xstep_comm _ 2 1]
  simp only [xstep_twice]
  simp [xstep, BitVec.shiftLeft_eq_zero]

theorem fill_get (c : Bool) (i : Nat) (hi : i < 64) : (fill c).getLsbD i = c := by
  cases c
  · change (0#64).getLsbD i = false
    exact BitVec.getLsbD_zero
  · change (BitVec.allOnes 64).getLsbD i = true
    simp only [BitVec.getLsbD_allOnes, hi, decide_true]

theorem prefixXor_scan : O5_prefixXor := by
  intro q c
  refine ⟨⟨?_, ?_⟩, ?_⟩
  · intro _
    have h := congrArg (fun m : Mask => m.getLsbD 0) (prefixXor_telescopes q)
    simp only [BitVec.getLsbD_xor, BitVec.getLsbD_shiftLeft] at h
    simp at h
    simp only [BitVec.getLsbD_xor, fill_get c 0 (by omega)]
    simpa [h] using (show ∀ a c : Bool, (a ^^ c ^^ a) = c by decide)
      ((prefixXor q).getLsbD 0) c
  · intro i hi
    have h := congrArg (fun m : Mask => m.getLsbD (i + 1)) (prefixXor_telescopes q)
    simp only [BitVec.getLsbD_xor, BitVec.getLsbD_shiftLeft, show ¬ i + 1 < 1 by omega,
      hi, decide_true, decide_false, Bool.not_false, Bool.and_true, Bool.true_and,
      Nat.add_one_sub_one] at h
    simp only [BitVec.getLsbD_xor, fill_get c (i + 1) hi, fill_get c i (by omega)]
    cases h₀ : (prefixXor q).getLsbD i <;>
      cases h₁ : (prefixXor q).getLsbD (i + 1) <;>
      cases h₂ : q.getLsbD i <;> cases h₃ : q.getLsbD (i + 1) <;>
      cases c <;> simp_all
  · simp only [BitVec.getLsbD_xor, fill_get c 63 (by omega)]
    cases c <;> simp

end Derive.Json.Proofs
