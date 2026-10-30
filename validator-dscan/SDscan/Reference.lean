import SDscan.Image
import SDscan.Contract
import SClean.ExecutablePath
import SClean.IRObservation
import SClean.ObserveRegions

/-! [inferred] The predecessor overlay changes only private image bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — every admitted target has an admitted predecessor, preserving all source padding.
-/
namespace SDscan.Reference
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def raw (cut : Fin 4) (a : EntryInput) (target : FragmentV1Machine.State) : Arm64.State :=
  {target.machine with mem := Overlay (before cut).toArtifact a.imageBase target.machine.mem}

def state (cut : Fin 4) (a : EntryInput) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  lift lexerS3 a (raw cut a target)

theorem extent_equal (cut : Fin 4) : (before cut).words.length = (after cut).words.length := by
  exact (word_count _).trans (word_count _).symm

theorem artifact (cut : Fin 4) (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target) :
    ArtifactEntryFor lexerS3 (before cut).toArtifact a (state cut a target) := by
  have nowrap : a.imageBase.toNat+4*(before cut).words.length ≤ 2^64 := by
    rw [extent_equal cut,←entry.extent]
    exact entry.noWrap
  refine {
    compatible := compatible ⟨cut.val,by omega⟩
    extent := by rw [extent_equal cut]; exact entry.extent
    pools := entry.pools
    placed := overlay_placed (before cut).toArtifact a.imageBase target.machine.mem nowrap
    aligned := entry.aligned
    poolBaseAligned := entry.poolBaseAligned
    noWrap := entry.noWrap
    entryInCode := ?_
    pc := entry.pc
    returnAligned := entry.returnAligned
    returnOutside := ?_
    frameAligned := entry.frameAligned
    frameNoWrap := entry.frameNoWrap
    canonical := rfl }
  · have pc : (state cut a target).machine.pc = a.imageBase := by
      change target.machine.pc = a.imageBase
      have pc := entry.pc
      change target.machine.pc = a.imageBase+0 at pc
      simpa using pc
    rw [pc]
    change CodePC (before cut).words (before cut).codeBitmap a.imageBase a.imageBase
    refine ⟨entry.aligned,⟨Nat.le_refl _,?_⟩,?_⟩
    · have count : (before cut).words.length = 6105 := word_count _
      rw [count]; omega
    · simp only [Nat.sub_self,Nat.zero_div]
      change (List.replicate (codePrefix ⟨cut.val,by omega⟩) true ++ _)[0]? = some true
      have positive : 0 < codePrefix ⟨cut.val,by omega⟩ := by unfold codePrefix; split <;> decide
      rw [List.getElem?_append_left (by simpa using positive)]
      simp [positive]
  · change ¬ (a.imageBase.toNat ≤ (target.machine.x 30).toNat ∧
        (target.machine.x 30).toNat < a.imageBase.toNat+4*(before cut).words.length)
    rw [extent_equal cut]
    exact entry.returnOutside

theorem machine (cut : Fin 4) (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (entry : MachineEntry lexerS3 (after cut).machine.mem (after cut).machine.initialized (after cut).machine.reg a memory target) :
    MachineEntry lexerS3 (before cut).machine.mem (before cut).machine.initialized (before cut).machine.reg
      a (state cut a target).machine.mem (state cut a target) := by
  exact ⟨by intros; rfl,rfl,entry.2.2.1,entry.2.2.2.1,entry.2.2.2.2.1,
    entry.2.2.2.2.2.1,entry.2.2.2.2.2.2.1,entry.2.2.2.2.2.2.2.1,entry.2.2.2.2.2.2.2.2⟩

theorem fixed_role (a : EntryInput) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) : region.role ≠ .constant := by
  simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> (intro impossible; cases impossible)

theorem preserve (cut : Fin 4) (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target)
    (region : Region) (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a)
    (address : Addr) (inside : region.Contains address) :
    (state cut a target).machine.mem address = target.machine.mem address := by
  have regionMember := SClean.ReferenceContract.fixed_member a region member
  have role := fixed_role a region member
  have different : region ≠ SPromote.ShiftedRegions.image a := by
    intro equal
    apply role
    rw [equal]
    rfl
  have compatible := contract.2.2.2.2.2.2.2.1 region regionMember
    (SPromote.ShiftedRegions.image a) (SPromote.ShiftedRegions.image_mem lexerS3 a) different
  have disjoint : region.Disjoint (SPromote.ShiftedRegions.image a) := by
    rcases compatible with separate | pool | pool
    · exact separate
    · exact False.elim (role pool.2.1)
    · exact False.elim (role pool.2.2.1)
  apply overlay_preserves (before cut).toArtifact a.imageBase target.machine.mem region _ address inside
  change a.imageBase.toNat+4*(before cut).words.length ≤ region.base.toNat ∨
    region.base.toNat+region.bytes ≤ a.imageBase.toNat
  rw [extent_equal cut,←entry.extent]
  exact disjoint.symm

theorem admitted (cut : Fin 4) (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machineEntry : MachineEntry lexerS3 (after cut).machine.mem (after cut).machine.initialized (after cut).machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target) :
    InputContract lexerS3 a (state cut a target).machine.mem := by
  have old := SPromote.ContractMemory.machine a memory target contract machineEntry
  have sourceEntry := artifact cut a target entry
  have pools := SPromote.CanonicalPools.matched lexerS3 (before cut).toArtifact a (state cut a target)
    sourceEntry SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique
  rcases old with ⟨max,cap,capMax,scratch,utf8Valid,padding,regions,pairs,names,oldPools⟩
  have bytes : ∀ i, i < a.n+64 →
      (state cut a target).machine.mem (a.source+BitVec.ofNat 64 i) = target.machine.mem (a.source+BitVec.ofNat 64 i) := by
    intro i bound
    let source := SPromote.ShiftedSourceBytes.region a
    have member : source ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := List.mem_cons_self
    have nowrap := (regions source (SClean.ReferenceContract.fixed_member a source member)).1
    exact preserve cut a memory target contract entry source member _
      (Hoare.CoreRules.region_offset_contains source nowrap i bound)
  refine ⟨max,cap,capMax,scratch,?_,?_,regions,pairs,names,pools⟩
  · have same : (List.range a.n).map (fun i => (state cut a target).machine.mem (a.source+BitVec.ofNat 64 i)) =
        (List.range a.n).map (fun i => target.machine.mem (a.source+BitVec.ofNat 64 i)) := by
      apply List.map_congr_left
      intro i member
      exact bytes i (by have := List.mem_range.mp member; omega)
    change Showcase.FragmentV1.utf8 _ = true at utf8Valid ⊢
    rw [same]
    exact utf8Valid
  · intro i bound
    rw [bytes (a.n+i) (by omega)]
    exact padding i bound

#print axioms artifact
#print axioms admitted
end SDscan.Reference
