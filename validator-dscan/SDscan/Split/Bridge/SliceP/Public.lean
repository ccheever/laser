import SDscan.Split.Bridge.Statements
import SDscan.Split.HelperIdent.ReadScope

/-! [inferred] The shape read domain has exactly 309 pool bytes. Direct
frame reads use the separate region argument, including relocated saved links.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive public-byte provenance from actual domains and region separation.
-/
namespace SDscan.Split.Bridge.SliceP
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

theorem region_public (run : SShape.Run) (region : Region)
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
    rw [run.entry.extent,SShape.DecodeFacts.word_count]
  change region.base.toNat+region.bytes ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ region.base.toNat at separate
  rw [extent] at separate
  apply Or.inl
  change ¬ (run.a.imageBase.toNat ≤ address.toNat ∧ address.toNat < run.a.imageBase.toNat+24420)
  change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
  omega

theorem ordinary_public (run : SShape.Run) (address : Addr)
    (ordinary : SClean.MachineMemory.Ordinary run.a address) : PublicByte run.a address := by
  obtain ⟨region,member,inside⟩ := ordinary
  apply region_public run region
  · rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ member
  · simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [privateFrameRegion]
  · exact inside

theorem pool_public (run : SShape.Run) (address : Addr)
    (inside : STune.Split.Values.SourceReads.PoolContains run.a address) : PublicByte run.a address := by
  have extent : run.a.imageBytes = 24420 := by
    rw [run.entry.extent,SShape.DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by
    rw [←extent]
    exact run.entry.noWrap
  have base : (run.a.imageBase+24108).toNat = run.a.imageBase.toNat+24108 :=
    Lower.add_toNat run.a.imageBase 24108 (by omega)
  let byte := address.toNat-(run.a.imageBase+24108).toNat
  have bound : byte < 309 := by
    unfold STune.Split.Values.SourceReads.PoolContains at inside
    dsimp [byte]
    omega
  apply Or.inr
  refine ⟨byte,bound,?_⟩
  apply BitVec.eq_of_toNat_eq
  rw [Lower.add_toNat (run.a.imageBase+24108) byte (by omega)]
  unfold STune.Split.Values.SourceReads.PoolContains at inside
  dsimp [byte]
  omega

theorem byte_domain_public (run : SShape.Run) (address : Addr)
    (domain : HelperIdent.ReadScope.ByteDomain run.a address) : PublicByte run.a address := by
  rcases domain with ordinary | pool
  · exact ordinary_public run address ordinary
  · exact pool_public run address pool

theorem frame_byte_public (run : SShape.Run) (offset : Nat) (bound : offset < 25904) :
    PublicByte run.a (run.a.frames+BitVec.ofNat 64 offset) := by
  apply region_public run (privateFrameRegion lexerS3 run.a) (privateFrameRegion_mem lexerS3 run.a)
    (by change BufferRole.frames ≠ .constant; decide)
  change run.a.frames.toNat ≤ _ ∧ _ < run.a.frames.toNat+25904
  rw [SPromote.PrivateMemory.byte_toNat run.a.frames offset 25904 run.entry.frameNoWrap bound]
  omega

#print axioms byte_domain_public
#print axioms frame_byte_public
end SDscan.Split.Bridge.SliceP
