import Layout.Dscan.SlicePF.Static

/-! [inferred] The paired contracts give one frame placement against both
pool placements. Pairing fixes the frame and kept domain independently of layout.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive full byte guards from admitted regions.
-/
namespace Layout.Dscan.SlicePF
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def thresholdRegion (base : Addr) : Region :=
  ⟨SClean.PoolBytes.threshold.name,.constant,base,309,
    SClean.PoolBytes.threshold.alignment,false⟩

theorem threshold_member (a : EntryInput) (base : Addr)
    (found : a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,base⟩) :
    thresholdRegion base ∈ entryRegions lexerS3 a := by
  have constants : lexerS3.constants = [SClean.PoolBytes.threshold] := rfl
  have pool : thresholdRegion base ∈ poolRegions lexerS3 a := by
    simp only [poolRegions,constants,List.filterMap_cons,List.filterMap_nil,found,
      Option.map_some,thresholdRegion,SClean.PoolBytes.threshold_size,List.mem_cons,
      List.not_mem_nil,or_false]
  rw [SPromote.ShiftedRegions.split]
  exact List.mem_append_right _ (List.mem_cons_of_mem _ pool)

theorem paired_pools {c : Candidate} {e : Entry c} (p : Pairing e) (checked : check c = true) :
    thresholdRegion p.policy.oldPool ∈ entryRegions lexerS3 p.a ∧
    thresholdRegion p.policy.newPool ∈ entryRegions lexerS3 e.a := by
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1.1
  constructor
  · apply threshold_member
    rw [p.artifact.pools,p.oldPool]
    rfl
  · apply threshold_member
    rw [e.artifact.pools,p.newPool]
    change (oldImage.toArtifact.poolOffsets.map (fun pool =>
      (⟨pool.name,e.a.imageBase+BitVec.ofNat 64
        (4*c.map.newCodeWords+(pool.offset-4*c.map.oldCodeWords))⟩ : PoolPlacement))).find?
        (·.name == SClean.PoolBytes.threshold.name) = _
    rw [oldCode]
    rfl

theorem frame_pool_ne (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (pool : Addr)
    (member : thresholdRegion pool ∈ entryRegions lexerS3 a)
    (n j : Nat) (hn : n < 25904) (hj : j < 309) :
    a.frames+BitVec.ofNat 64 n ≠ pool+BitVec.ofNat 64 j := by
  have separate := privateFrameRegion_disjoint contract member (by
    change BufferRole.constant ≠ .frames
    decide)
  have frameNoWrap := (contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem lexerS3 a)).1
  have poolNoWrap := (contract.2.2.2.2.2.2.1 _ member).1
  change a.frames.toNat+25904 ≤ 2^64 at frameNoWrap
  change pool.toNat+309 ≤ 2^64 at poolNoWrap
  intro equal
  have nums := congrArg BitVec.toNat equal
  rw [coordinate_toNat _ n (by omega),coordinate_toNat _ j (by omega)] at nums
  change a.frames.toNat+25904 ≤ pool.toNat ∨ pool.toNat+309 ≤ a.frames.toNat at separate
  omega

theorem placement {c : Candidate} {e : Entry c} (p : Pairing e) (checked : check c = true) :
    FramePlacement p.policy frameSpec p.a.frames := by
  have nowrap : p.a.frames.toNat+25904 ≤ 2^64 := p.artifact.frameNoWrap
  have slotBounds : ∀ off ∈ SPromote.Context.links, off+8 ≤ 25904 := by
    have checked := frameSpec_checked
    simp only [FrameSpec.check,frameSpec,Bool.and_eq_true] at checked
    intro off member
    exact of_decide_eq_true (List.all_eq_true.mp checked.1 off member)
  refine ⟨nowrap,p.slots,?_,?_⟩
  · intro n bound outside
    rw [p.keep]
    constructor
    · refine ⟨privateFrameRegion lexerS3 p.a,?_,?_⟩
      · simp [SPromote.ShiftedRegions.fixedRegions]
      · change p.a.frames.toNat ≤ _ ∧ _ < p.a.frames.toNat+25904
        rw [coordinate_toNat _ n (by change n < 25904 at bound; omega)]
        change n < 25904 at bound
        omega
    · intro off member ⟨j,small,equal⟩
      have limit := slotBounds off member
      have disjoint := outside off member
      change n < 25904 at bound
      have nums := congrArg BitVec.toNat equal
      rw [BitVec.add_assoc,←BitVec.ofNat_add] at nums
      rw [coordinate_toNat _ n (by omega),coordinate_toNat _ (off+j) (by omega)] at nums
      omega
  · intro n bound j small
    have pools := paired_pools p checked
    rw [p.poolBytes] at small
    constructor
    · exact frame_pool_ne p.a p.memory p.contract p.policy.oldPool pools.1 n j bound small
    · rw [p.frames]
      exact frame_pool_ne e.a e.memory e.contract p.policy.newPool pools.2 n j bound small

#print axioms placement
end Layout.Dscan.SlicePF
