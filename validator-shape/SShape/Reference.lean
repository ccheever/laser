import SShape.MacroChecks
import SClean.ExecutablePath
import SClean.IRObservation
import SClean.ObserveRegions

/-!
[inferred] A tuned reference replaces only image bytes. Identical extent and
pool placement avoid a fresh-address search and leave entry metadata intact.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — admit the actual source of the post-tune simulation.
-/
namespace SShape.Reference
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def raw (a : EntryInput) (target : FragmentV1Machine.State) : Arm64.State :=
  {target.machine with mem := Overlay STune.tunedImage.toArtifact a.imageBase target.machine.mem}

def state (a : EntryInput) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  lift lexerS3 a (raw a target)

theorem extent_equal : STune.tunedImage.words.length = shapedImage.words.length := by
  rw [STune.DecodeFacts.word_count,DecodeFacts.word_count]

theorem artifact (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 shapedImage.toArtifact a target) :
    ArtifactEntryFor lexerS3 STune.tunedImage.toArtifact a (state a target) := by
  have nowrap : a.imageBase.toNat+4*STune.tunedImage.words.length ≤ 2^64 := by
    rw [extent_equal,←entry.extent]
    exact entry.noWrap
  refine {
    compatible := STune.tuned_compatible
    extent := by rw [extent_equal]; exact entry.extent
    pools := entry.pools
    placed := overlay_placed STune.tunedImage.toArtifact a.imageBase target.machine.mem nowrap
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
  · have atRoot := Word.codePC_index lexerS3 STune.tunedImage a STune.tuned_placement
      entry.aligned nowrap 0 (by rw [STune.DecodeFacts.instruction_count]; decide)
    have pc : (state a target).machine.pc = a.imageBase := by
      change target.machine.pc = a.imageBase
      have root := entry.pc
      change target.machine.pc = a.imageBase+BitVec.ofNat 64 0 at root
      simpa using root
    rw [pc]
    simpa using atRoot
  · change ¬ (a.imageBase.toNat ≤ (target.machine.x 30).toNat ∧
        (target.machine.x 30).toNat < a.imageBase.toNat+4*STune.tunedImage.words.length)
    rw [extent_equal]
    exact entry.returnOutside

theorem machine (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (entry : MachineEntry lexerS3 shapedImage.machine.mem shapedImage.machine.initialized shapedImage.machine.reg a memory target) :
    MachineEntry lexerS3 STune.tunedImage.machine.mem STune.tunedImage.machine.initialized STune.tunedImage.machine.reg
      a (state a target).machine.mem (state a target) := by
  exact ⟨by intros; rfl,rfl,entry.2.2.1,entry.2.2.2.1,entry.2.2.2.2.1,
    entry.2.2.2.2.2.1,entry.2.2.2.2.2.2.1,entry.2.2.2.2.2.2.2.1,entry.2.2.2.2.2.2.2.2⟩

theorem fixed_role (a : EntryInput) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) : region.role ≠ .constant := by
  simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> (intro impossible; cases impossible)

theorem preserve (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : ArtifactEntryFor lexerS3 shapedImage.toArtifact a target)
    (region : Region) (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a)
    (address : Addr) (inside : region.Contains address) :
    (state a target).machine.mem address = target.machine.mem address := by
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
  apply overlay_preserves STune.tunedImage.toArtifact a.imageBase target.machine.mem region _ address inside
  change a.imageBase.toNat+4*STune.tunedImage.words.length ≤ region.base.toNat ∨
    region.base.toNat+region.bytes ≤ a.imageBase.toNat
  rw [extent_equal,←entry.extent]
  exact disjoint.symm

theorem admitted (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machineEntry : MachineEntry lexerS3 shapedImage.machine.mem shapedImage.machine.initialized shapedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 shapedImage.toArtifact a target) :
    InputContract lexerS3 a (state a target).machine.mem := by
  have old := SPromote.ContractMemory.machine a memory target contract machineEntry
  have sourceEntry := artifact a target entry
  have pools := SPromote.CanonicalPools.matched lexerS3 STune.tunedImage.toArtifact a (state a target)
    sourceEntry SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique
  rcases old with ⟨max,cap,capMax,scratch,utf8Valid,padding,regions,pairs,names,oldPools⟩
  have bytes : ∀ i, i < a.n+64 →
      (state a target).machine.mem (a.source+BitVec.ofNat 64 i) = target.machine.mem (a.source+BitVec.ofNat 64 i) := by
    intro i bound
    let source := SPromote.ShiftedSourceBytes.region a
    have member : source ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := List.mem_cons_self
    have nowrap := (regions source (SClean.ReferenceContract.fixed_member a source member)).1
    exact preserve a memory target contract entry source member _
      (Hoare.CoreRules.region_offset_contains source nowrap i bound)
  refine ⟨max,cap,capMax,scratch,?_,?_,regions,pairs,names,pools⟩
  · have same : (List.range a.n).map (fun i => (state a target).machine.mem (a.source+BitVec.ofNat 64 i)) =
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
end SShape.Reference
