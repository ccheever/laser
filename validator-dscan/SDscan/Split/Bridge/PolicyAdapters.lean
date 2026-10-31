import SDscan.Split.Bridge.Statements
import SDscan.Split.Quote.CommonRegions

/-! [observed] Small policy combinators and the Q-load source-byte adapter.
No replay theorem or slice hypothesis is proved by these adapters.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish public byte provenance from access permission.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem policyPath_append (policy : Instr → FragmentV1Machine.State → Prop)
    (left right : List Instr) (state : FragmentV1Machine.State) :
    PolicyPath policy (left++right) state ↔
      PolicyPath policy left state ∧ PolicyPath policy right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [PolicyPath,Word.execute]
  | cons instruction rest ih =>
    simp only [List.cons_append,PolicyPath,Word.execute,ih,and_assoc]

/-- [observed] Use region separation directly; Quote.commonByte would also
allow three pool-padding bytes that Footprint does not permit. -/
theorem quote_region_public (run : Run 2) (region : Region)
    (member : region ∈ entryRegions lexerS3 run.a) (role : region.role ≠ .constant)
    (address : Addr) (inside : region.Contains address) : PublicByte run.a address := by
  have different : region ≠ SPromote.ShiftedRegions.image run.a := by
    intro equal
    exact role (by rw [equal]; rfl)
  have compatible := run.contract.2.2.2.2.2.2.2.1 region member
    (SPromote.ShiftedRegions.image run.a) (SPromote.ShiftedRegions.image_mem lexerS3 run.a) different
  have separate : region.Disjoint (SPromote.ShiftedRegions.image run.a) := by
    rcases compatible with apart | pool | pool
    · exact apart
    · exact False.elim (role pool.2.1)
    · exact False.elim (role pool.2.2.1)
  have extent : run.a.imageBytes = 24420 := by
    rw [run.entry.extent,show (after 2).words.length = 6105 from word_count 3]
  change region.base.toNat+region.bytes ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ region.base.toNat at separate
  rw [extent] at separate
  apply Or.inl
  change ¬ (run.a.imageBase.toNat ≤ address.toNat ∧ address.toNat < run.a.imageBase.toNat+24420)
  change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
  omega

theorem quote_source_public (run : Run 2) (offset : Nat) (bound : offset < run.a.n+64) :
    PublicByte run.a (run.a.source+BitVec.ofNat 64 offset) := by
  exact quote_region_public run (Contract.sourceRegion run.a) (Contract.source_member run.a)
    (by change BufferRole.source ≠ .constant; decide) _
    (Hoare.CoreRules.region_offset_contains _
      (Contract.source_noWrap run.a run.memory run.contract) offset bound)

/-- [observed] The whole 16-byte load, even at cursor=n, is public. The
canonical contract supplies 64 bytes of padding, not an inferred permission. -/
theorem quote_qload_public (run : Run 2) (cursor : Nat) (bound : cursor ≤ run.a.n)
    (byte : Nat) (small : byte < 16) :
    PublicByte run.a (run.a.source+BitVec.ofNat 64 cursor+BitVec.ofNat 64 byte) := by
  rw [BitVec.add_assoc,←BitVec.ofNat_add]
  exact quote_source_public run (cursor+byte) (by omega)

#print axioms quote_qload_public
end SDscan.Split.Bridge
