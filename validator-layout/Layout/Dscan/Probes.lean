import Layout.Dscan.Relation
import Layout.BoundsTests
import Layout.Tests
import Layout.SourceGuards
import Layout.PCRelation
import SDscan.Split.Bridge.SliceP.Shape

/-! [observed] Falsity probes run before freezing the shared relation.
These are executions and logical obstructions, not proofs of the slices.
-- @ref LLP 0002.003.001#76-route-b-layer-1-and-the-layout-pilot-measured-prices — retain the pilot's alias and range counterexamples.
-/
namespace Layout.Dscan.Probes
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem link_slots_good : SDscan.Split.Bridge.GoodSlots SPromote.Context.links := by
  unfold SDscan.Split.Bridge.GoodSlots
  decide +kernel

/-- The stronger proof object underneath P classifies READS as well as
stores. Unlike P's public-byte projection, this really excludes link aliases. -/
theorem classified_avoids_links (frame : Addr) (nowrap : frame.toNat+25904 ≤ 2^64)
    (event : Lower.Access) (classified : SDscan.Split.HelperIdent.FrameScope.Classified frame event) :
    SPromote.Scope.Outside frame SPromote.Context.links event.addr event.bytes :=
  SDscan.Split.Bridge.SliceP.classified_scope frame SPromote.Context.links link_slots_good nowrap event classified

theorem shape_retains_read_classification (run : SShape.Run) :
    SDscan.Split.HelperIdent.FrameScope.Path run.a.frames run.shaped run.target :=
  (SDscan.Split.HelperIdent.ShapeScope.shaped run).1

theorem public_includes_link (run : SShape.Run) (offset : Nat)
    (member : offset ∈ SPromote.Context.links) :
    SDscan.Split.Bridge.PublicByte run.a (run.a.frames+BitVec.ofNat 64 offset) ∧
    Window (run.a.frames+BitVec.ofNat 64 offset) 8
      (run.a.frames+BitVec.ofNat 64 offset) := by
  have bound := SPromote.ProtectedMemory.link_bounds offset member
  exact ⟨SDscan.Split.Bridge.SliceP.frame_byte_public run offset (by omega),
    ⟨0,by decide,by simp⟩⟩

theorem alias_saved_links_differ :
    (Arm64.run 4 (AddressUse.Obstructions.aliasInitial AddressUse.Obstructions.aliasOld)).map
      (fun s => s.mem.readLE 4104 8) = some 12 ∧
    (Arm64.run 3 (AddressUse.Obstructions.aliasInitial AddressUse.Obstructions.aliasNew)).map
      (fun s => s.mem.readLE 4104 8) = some 8 := by decide +kernel

theorem equal_fuel_is_false :
    (Arm64.run 3 (Layout.Obstructions.initial Layout.Obstructions.adrNew)) = none := by
  decide +kernel

theorem actual_dscan_hole : oldWords[4359]? = some 0 ∧ decode 0 = none := by
  decide +kernel

def holeWords : Array (BitVec 32) := #[0x14000002,0,0xd65f03c0]
def holeMap : Layout.Certificate := {
  oldCodeWords := 3, newCodeWords := 3, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.unchanged⟩,⟨1,1,1,.unchanged⟩,⟨2,1,2,.unchanged⟩]
  order := #[0,1,2], positions := #[0,1,2] }

theorem sparse_identity_accepted : structural holeWords holeWords holeMap = true ∧
    Layout.check holeWords holeWords holeMap = false := by decide +kernel

theorem hole_not_executable (s : FragmentV1Machine.State)
    (fetch : s.machine.mem.readLE s.machine.pc 4 = 0) :
    FragmentV1Machine.step s = none := by
  unfold FragmentV1Machine.step Arm64.step
  rw [fetch]
  rfl

def trampolineOld : Array (BitVec 32) :=
  #[0x14000001,0xaa1e03e1,0x94000003,0xaa0103fe,0xd65f03c0,0xd65f03c0]
def trampolineNew : Array (BitVec 32) :=
  #[0xaa1e03e1,0x94000002,0x14000002,0xd65f03c0,0xaa0103fe,0xd65f03c0]
def trampolineMap : Layout.Certificate := {
  oldCodeWords := 6, newCodeWords := 6, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.deleteJump⟩,⟨1,2,0,.insertJump⟩,⟨3,2,4,.unchanged⟩,⟨5,1,3,.unchanged⟩]
  order := #[0,1,3,2], positions := #[0,1,3,2] }

theorem trampoline_checked : Layout.check trampolineOld trampolineNew trampolineMap = true := by
  decide +kernel

theorem raw_lr_needs_resume :
    AddressUse.Resume trampolineOld trampolineMap 0 0 256 12 8 ∧
    ¬ CodeRel trampolineMap 0 0 12 8 := by
  constructor
  · exact Or.inr ⟨⟨1,2,0,.insertJump⟩,by simp [trampolineMap],12,by decide,by decide,by decide⟩
  · rintro ⟨o,n,small,mapped,oldPC,newPC⟩
    have ho : o%2^64 = 12 := by simpa using congrArg BitVec.toNat oldPC.symm
    have hn : n%2^64 = 8 := by simpa using congrArg BitVec.toNat newPC.symm
    change o < 24 at small
    have equal : o = 12 := by omega
    subst o
    have eq : n = 16 := Option.some.inj mapped.symm
    subst n
    contradiction

/-- [observed] Sol's regression changes code size by one inserted jump.
The same entry PC has two pilot PCRel images, but only one CodeRel image. -/
def growingOld : Array (BitVec 32) := #[0xaa0003e0,0xd65f03c0]
def growingNew : Array (BitVec 32) := #[0xaa0003e0,0x14000001,0xd65f03c0]
def growingMap : Layout.Certificate := {
  oldCodeWords := 2, newCodeWords := 3, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.insertJump⟩,⟨1,1,2,.unchanged⟩]
  order := #[0,1], positions := #[0,1] }

theorem growing_checked : Layout.check growingOld growingNew growingMap = true := by
  decide +kernel

theorem pilot_pc_is_not_functional (oldBase newBase : Addr) :
    PCRel growingMap oldBase newBase oldBase newBase ∧
    PCRel growingMap oldBase newBase oldBase (newBase+4) ∧ newBase ≠ newBase+4 := by
  refine ⟨⟨0,0,by decide,by simp,by simp⟩,
    ⟨2^64,2^64+4,by decide,by simp,by simp [BitVec.ofNat_add]⟩,?_⟩
  intro equal
  have cancelled := (BitVec.add_right_inj newBase).mp (by simpa using equal : newBase+0 = newBase+4)
  exact (by decide : (0 : Addr) ≠ 4) cancelled

theorem oversized_code_offset_rejected (oldBase newBase : Addr) :
    ¬ CodeRel growingMap oldBase newBase oldBase (newBase+4) := by
  intro falseRelated
  have right : CodeRel growingMap oldBase newBase oldBase newBase :=
    ⟨0,0,by decide,by decide,by simp,by simp⟩
  exact (pilot_pc_is_not_functional oldBase newBase).2.2
    (CodeRel.functional (by decide) right falseRelated)

theorem trampoline_actual_returns :
    (Arm64.run 4 (Layout.Obstructions.initial trampolineOld)).map (fun s => (s.pc,s.x 30)) = some (12,12) ∧
    (Arm64.run 3 (Layout.Obstructions.initial trampolineNew)).map (fun s => (s.pc,s.x 30)) = some (8,8) ∧
    (Arm64.run 4 (Layout.Obstructions.initial trampolineNew)).map (fun s => (s.pc,s.x 30)) = some (16,8) ∧
    (Arm64.run 6 (Layout.Obstructions.initial trampolineNew)).map (fun s => (s.pc,s.x 30)) = some (256,256) := by
  decide +kernel

theorem pool_padding_is_not_readable : ¬ (309+Size.b.bytes ≤ 309) := by decide +kernel
theorem unaligned_slot_overlap_rejected : FrameSpec.access ⟨32,[8]⟩ 7 2 = false := by decide +kernel
theorem same_base_extent_is_not_valid :
    (2^64-8)+8 ≤ 2^64 ∧ ¬ ((2^64-8)+12 ≤ 2^64) := by decide +kernel

#print axioms link_slots_good
#print axioms classified_avoids_links
#print axioms shape_retains_read_classification
#print axioms public_includes_link
#print axioms alias_saved_links_differ
#print axioms equal_fuel_is_false
#print axioms actual_dscan_hole
#print axioms sparse_identity_accepted
#print axioms hole_not_executable
#print axioms trampoline_checked
#print axioms raw_lr_needs_resume
#print axioms CodeRel.functional
#print axioms CodeRel.functional_checked
#print axioms OldExecution.code_offset
#print axioms growing_checked
#print axioms pilot_pc_is_not_functional
#print axioms oversized_code_offset_rejected
#print axioms trampoline_actual_returns
#print axioms pool_padding_is_not_readable
#print axioms unaligned_slot_overlap_rejected
#print axioms same_base_extent_is_not_valid
#print axioms Layout.Tests.complemented_results
#print axioms Layout.Tests.inserted_new_pending
#print axioms Layout.Tests.inserted_new_return
#print axioms Layout.BoundsTests.alias_all_finite_checks
#print axioms AddressUse.Obstructions.alias_guard_impossible
#print axioms AddressUse.Obstructions.range_old_result
#print axioms AddressUse.Obstructions.range_new_result
#print axioms AddressUse.Obstructions.reject_pool_result
#print axioms AddressUse.Obstructions.reject_link_copy
#print axioms AddressUse.Obstructions.reject_pool_store
#print axioms AddressUse.source_access_avoids_slot
end Layout.Dscan.Probes
