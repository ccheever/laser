import Layout.Dscan.Slices

/-! [inferred] Access permission transport uses the fixed regions and the
declared 309-byte threshold pool, including their ghost bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — supply safety on the actual emitted segment.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000

theorem fixed_member (a : EntryInput) (r : Region)
    (member : r ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) :
    r ∈ entryRegions lexerS3 a := by
  rw [SPromote.ShiftedRegions.split]
  exact List.mem_append_left _ member

theorem fixed_nonconstant (a : EntryInput) (r : Region)
    (member : r ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) : r.role ≠ .constant := by
  simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> intro impossible <;> cases impossible

theorem nonfixed_constant (a : EntryInput) (r : Region)
    (member : r ∈ entryRegions lexerS3 a)
    (outside : r ∉ SPromote.ShiftedRegions.fixedRegions lexerS3 a) : r.role = .constant := by
  rw [SPromote.ShiftedRegions.split] at member
  rcases List.mem_append.mp member with fixed | other
  · exact False.elim (outside fixed)
  · rcases List.mem_cons.mp other with rfl | pool
    · rfl
    · obtain ⟨decl,_,found⟩ := List.mem_filterMap.mp pool
      cases lookup : a.pools.find? (·.name == decl.name) with
      | none => simp [lookup] at found
      | some placement =>
        have same := Option.some.inj (by simpa [lookup] using found)
        rw [←same]

theorem fixed_outside_constant (a : EntryInput) (m : Mem)
    (contract : InputContract lexerS3 a m) (r : Region)
    (member : r ∈ entryRegions lexerS3 a) (constant : r.role = .constant)
    (address : Addr) (fixed : FixedByte a address) : ¬ r.Contains address := by
  obtain ⟨other,present,inside⟩ := fixed
  have nonconstant := fixed_nonconstant a other present
  have distinct : other ≠ r := by intro same; exact nonconstant (same ▸ constant)
  have compatible := contract.2.2.2.2.2.2.2.1 other (fixed_member a other present) r member distinct
  rcases compatible with separate | pool | pool
  · intro contained
    unfold Region.Disjoint at separate
    unfold Region.Contains at inside contained
    omega
  · exact False.elim (nonconstant pool.2.1)
  · exact False.elim (nonconstant pool.2.2.1)

theorem entry_regions {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (rel : Dscan.Related run typing k s t) :
    s.entry.regions = entryRegions lexerS3 p.a ∧ t.entry.regions = entryRegions lexerS3 e.a := by
  constructor
  · rw [rel.oldEntry,p.artifact.canonical]; rfl
  · rw [rel.newEntry,e.artifact.canonical]; rfl

theorem fixed_access {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (rel : Dscan.Related run typing k s t) (event : Lower.Access)
    (positive : 0 < event.bytes) (allowed : AccessAllowed s event)
    (fixed : ∀ byte, byte < event.bytes → FixedByte p.a (event.addr+BitVec.ofNat 64 byte)) :
    AccessAllowed t event := by
  obtain ⟨nowrap,r,member,rwrap,lower,upper,permission⟩ := allowed
  have regions := entry_regions rel
  rw [regions.1] at member
  have present : r ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 p.a := by
    apply Classical.byContradiction
    intro outside
    apply fixed_outside_constant p.a p.memory p.contract r member
      (nonfixed_constant p.a r member outside) event.addr
      (by simpa using fixed 0 positive)
    unfold Region.Contains
    constructor <;> omega
  have targetMember : r ∈ t.entry.regions := by
    rw [regions.2]
    apply fixed_member
    rw [←p.fixed]
    exact present
  refine ⟨nowrap,r,targetMember,rwrap,lower,upper,?_⟩
  cases load : event.load with
  | false => simpa [load] using permission
  | true =>
    simp only [load,ite_true] at permission ⊢
    intro byte bound
    rw [←rel.ghosts _ (fixed byte bound)]
    exact permission byte bound

theorem store_fixed {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (rel : Dscan.Related run typing k s t) (address : Addr) (bytes : Nat)
    (allowed : AccessAllowed s ⟨false,address,bytes⟩) :
    ∀ byte, byte < bytes → FixedByte p.a (address+BitVec.ofNat 64 byte) := by
  obtain ⟨nowrap,r,member,rwrap,lower,upper,writable,source,constant⟩ := allowed
  rw [(entry_regions rel).1] at member
  have present : r ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 p.a := by
    apply Classical.byContradiction
    intro outside
    exact constant (nonfixed_constant p.a r member outside)
  intro byte bound
  refine ⟨r,present,?_⟩
  change address.toNat+bytes ≤ 2^64 at nowrap
  change r.base.toNat ≤ address.toNat at lower
  change address.toNat+bytes ≤ r.base.toNat+r.bytes at upper
  unfold Region.Contains
  rw [coordinate_toNat address byte (by omega)]
  constructor <;> omega

theorem links_bounded : SPromote.Context.links.all (fun offset => decide (offset+8 ≤ 25904)) = true := by
  decide +kernel

theorem slot_fixed {c : Candidate} {e : Entry c} (p : Pairing e)
    (slot : Addr) (member : slot ∈ p.policy.slots) :
    ∀ byte, byte < 8 → FixedByte p.a (slot+BitVec.ofNat 64 byte) := by
  rw [p.slots] at member
  obtain ⟨offset,present,rfl⟩ := List.mem_map.mp member
  have bound := of_decide_eq_true (List.all_eq_true.mp links_bounded offset present)
  have nowrap := p.artifact.frameNoWrap
  change p.a.frames.toNat+25904 ≤ 2^64 at nowrap
  intro byte small
  refine ⟨privateFrameRegion lexerS3 p.a,?_,?_⟩
  · simp [SPromote.ShiftedRegions.fixedRegions]
  · change p.a.frames.toNat ≤ _ ∧ _ < p.a.frames.toNat+25904
    rw [BitVec.add_assoc,←BitVec.ofNat_add,coordinate_toNat p.a.frames (offset+byte) (by omega)]
    constructor <;> omega

def thresholdRegion (base : Addr) : Region := ⟨"$threshold",.constant,base,309,1,false⟩

theorem threshold_region (a : EntryInput) (base : Addr)
    (found : a.pools.find? (·.name == "$threshold") = some ⟨"$threshold",base⟩) :
    thresholdRegion base ∈ entryRegions lexerS3 a := by
  rw [SPromote.ShiftedRegions.split]
  apply List.mem_append_right
  apply List.mem_cons_of_mem
  change thresholdRegion base ∈ poolRegions lexerS3 a
  have constants : lexerS3.constants = [LaserFragment.program.constants[0]] := rfl
  simp only [poolRegions,constants,List.filterMap_cons,List.filterMap_nil]
  have name : (LaserFragment.program.constants[0]).name = "$threshold" := rfl
  rw [name,found]
  exact List.mem_singleton_self _

theorem paired_pools {c : Candidate} {e : Entry c} (p : Pairing e) (checked : check c = true) :
    thresholdRegion p.policy.oldPool ∈ entryRegions lexerS3 p.a ∧
    thresholdRegion p.policy.newPool ∈ entryRegions lexerS3 e.a := by
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1.1
  constructor
  · apply threshold_region
    rw [p.artifact.pools,p.oldPool]
    rfl
  · apply threshold_region
    rw [e.artifact.pools,p.newPool]
    change (oldImage.toArtifact.poolOffsets.map (fun pool =>
      (⟨pool.name,e.a.imageBase+BitVec.ofNat 64
        (4*c.map.newCodeWords+(pool.offset-4*c.map.oldCodeWords))⟩ : PoolPlacement))).find?
        (·.name == "$threshold") = _
    rw [oldCode]
    rfl

theorem pool_access {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (checked : check c = true) (rel : Dscan.Related run typing k s t)
    (offset bytes : Nat) (positive : 0 < bytes) (bound : offset+bytes ≤ 309)
    (allowed : AccessAllowed s ⟨true,p.policy.oldPool+BitVec.ofNat 64 offset,bytes⟩) :
    AccessAllowed t ⟨true,p.policy.newPool+BitVec.ofNat 64 offset,bytes⟩ := by
  have present := (paired_pools p checked).2
  have nowrap := (e.contract.2.2.2.2.2.2.1 _ present).1
  change p.policy.newPool.toNat+309 ≤ 2^64 at nowrap
  have address : (p.policy.newPool+BitVec.ofNat 64 offset).toNat = p.policy.newPool.toNat+offset :=
    coordinate_toNat _ _ (by omega)
  refine ⟨?_,thresholdRegion p.policy.newPool,?_,?_,?_,?_,?_⟩
  · change (p.policy.newPool+BitVec.ofNat 64 offset).toNat+bytes ≤ 2^64
    rw [address]; omega
  · rw [(entry_regions rel).2]; exact present
  · exact nowrap
  · change p.policy.newPool.toNat ≤ (p.policy.newPool+BitVec.ofNat 64 offset).toNat
    rw [address]; omega
  · change (p.policy.newPool+BitVec.ofNat 64 offset).toNat+bytes ≤ p.policy.newPool.toNat+309
    rw [address]; omega
  · intro byte small
    change byte < bytes at small
    have initialized := allowed.2.choose_spec.2.2.2.2 byte small
    have equal : s.initialized (p.policy.oldPool+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        t.initialized (p.policy.newPool+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
      simpa only [BitVec.ofNat_add,BitVec.add_assoc] using rel.poolGhosts (offset+byte) (by omega)
    exact equal.symm.trans initialized

#print axioms fixed_access
#print axioms pool_access
end Layout.Dscan.SliceD
