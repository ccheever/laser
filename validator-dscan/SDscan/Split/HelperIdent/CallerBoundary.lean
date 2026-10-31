import SDscan.Split.HelperIdent.ScalarLookahead
import Validator.Showcase.BodyProof

/-! [inferred] A letter returned by byte-at must precede the logical EOF.
This derives the cursor bound from the caller's actual letter test and LF
padding, rather than from an unrelated safe-completion assumption.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use the registered 64 LF bytes as a termination sentinel.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem at_letter_before_end (a : EntryInput) (small : a.n+64 < 2^64) (s : Arm64.State)
    (source : atSource s = a.source) (capacity : atCapacity s = BitVec.ofNat 64 (a.n+64))
    (padding : ∀ i, i < 64 → byteAt s.mem a.source (a.n+i) = 10)
    (letter : Spec.letter ((atResult s).setWidth 8) = true) : (atIndex s).toNat < a.n := by
  by_cases inside : (atIndex s).toNat < (atCapacity s).toNat
  · have upper : (atIndex s).toNat < a.n+64 := by
      rw [capacity,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] at inside
      exact inside
    by_cases before : (atIndex s).toNat < a.n
    · exact before
    · have lf := padding ((atIndex s).toNat-a.n) (by omega)
      have num : a.n+((atIndex s).toNat-a.n) = (atIndex s).toNat := by omega
      rw [num] at lf
      have address : a.source+atIndex s = a.source+BitVec.ofNat 64 (atIndex s).toNat := by
        rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
      simp only [atResult,if_pos inside,source,BitVec.setWidth_setWidth_of_le _ (by decide : 8 ≤ 64),
        BitVec.setWidth_eq,IdentStep.load_byte,address] at letter
      change Spec.letter (byteAt s.mem a.source (atIndex s).toNat) = true at letter
      rw [lf] at letter
      contradiction
  · simp only [atResult,if_neg inside] at letter
    have falseLetter : Spec.letter (((0#64).setWidth 8)) = false := by decide +kernel
    have same : Spec.letter (((0 : Addr).setWidth 8)) = false := by decide +kernel
    exact False.elim (Bool.noConfusion (same.symm.trans letter))

#print axioms at_letter_before_end
end SDscan.Split.HelperIdent
