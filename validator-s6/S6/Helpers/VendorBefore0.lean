import S6.Helpers.VendorModel

/-!
[inferred] Finite checked prefix paths; no lexical input restriction is added.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — universal vendor prefix checks.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 30000000
set_option maxErrors 10
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem vendor_before0_joint (a : EntryInput) (m : Mem) (start limit : Nat)
    (hn : a.n ≤ 16777214) (hs : start ≤ limit) (hl : limit ≤ a.n)
    (h8 : ¬ start+8 < limit)
    (h7 : ¬ start+7 < limit) :
    ∃ env flow, vendorBeforeExec a m [("start@3890",u64 start),("limit@3903",u64 limit)] vendorBeforeCode =
      .ok (env,flow) ∧ VendorBeforeResult a m start limit env flow ∧ VendorBeforeMeaning a m start limit env flow := by
  classical
  have hi0 : start+0 < a.n+64 := by omega
  have ha0 : BitVec.ofNat 64 start + BitVec.ofNat 64 0 = BitVec.ofNat 64 (start+0) := (BitVec.ofNat_add start 0).symm
  have hf0 := safe_size_add start 0 (by omega)
  have hi1 : start+1 < a.n+64 := by omega
  have ha1 : BitVec.ofNat 64 start + BitVec.ofNat 64 1 = BitVec.ofNat 64 (start+1) := (BitVec.ofNat_add start 1).symm
  have hf1 := safe_size_add start 1 (by omega)
  have hi2 : start+2 < a.n+64 := by omega
  have ha2 : BitVec.ofNat 64 start + BitVec.ofNat 64 2 = BitVec.ofNat 64 (start+2) := (BitVec.ofNat_add start 2).symm
  have hf2 := safe_size_add start 2 (by omega)
  have hi3 : start+3 < a.n+64 := by omega
  have ha3 : BitVec.ofNat 64 start + BitVec.ofNat 64 3 = BitVec.ofNat 64 (start+3) := (BitVec.ofNat_add start 3).symm
  have hf3 := safe_size_add start 3 (by omega)
  have hi4 : start+4 < a.n+64 := by omega
  have ha4 : BitVec.ofNat 64 start + BitVec.ofNat 64 4 = BitVec.ofNat 64 (start+4) := (BitVec.ofNat_add start 4).symm
  have hf4 := safe_size_add start 4 (by omega)
  have hi5 : start+5 < a.n+64 := by omega
  have ha5 : BitVec.ofNat 64 start + BitVec.ofNat 64 5 = BitVec.ofNat 64 (start+5) := (BitVec.ofNat_add start 5).symm
  have hf5 := safe_size_add start 5 (by omega)
  have hi6 : start+6 < a.n+64 := by omega
  have ha6 : BitVec.ofNat 64 start + BitVec.ofNat 64 6 = BitVec.ofNat 64 (start+6) := (BitVec.ofNat_add start 6).symm
  have hf6 := safe_size_add start 6 (by omega)
  have hi7 : start+7 < a.n+64 := by omega
  have ha7 : BitVec.ofNat 64 start + BitVec.ofNat 64 7 = BitVec.ofNat 64 (start+7) := (BitVec.ofNat_add start 7).symm
  have hf7 := safe_size_add start 7 (by omega)
  have hi8 : start+8 < a.n+64 := by omega
  have ha8 : BitVec.ofNat 64 start + BitVec.ofNat 64 8 = BitVec.ofNat 64 (start+8) := (BitVec.ofNat_add start 8).symm
  have hf8 := safe_size_add start 8 (by omega)
  vendor_joint_fail start

#print axioms vendor_before0_joint
end S6.Pilot
