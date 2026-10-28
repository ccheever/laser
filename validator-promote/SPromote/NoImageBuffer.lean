import SPromote.BufferProvenance
import SPromote.PublicFootprint
import SInline.Boundary

/-!
[inferred] Neither initial buffers nor forwarded buffer formals can name the
image region. This applies to every reached inline IR configuration.
-- @ref LLP 0002.003#118-s4-the-route — distinguish canonical pool buffers from raw image permission.
-/
namespace SPromote.NoImageBuffer
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem entry_buffers (a : EntryInput) (buffer : Buffer) (member : buffer ∈ entryBuffers lexerS3 a) : buffer.region ≠ "$image" := by
  unfold entryBuffers at member
  rcases List.mem_append.mp member with fixed | pool
  · have checked : ((entryBuffers lexerS3 a).take 6).all (fun b => b.region != "$image") = true := rfl
    exact bne_iff_ne.mp (List.all_eq_true.mp checked buffer fixed)
  · obtain ⟨region,regionMember,rfl⟩ := List.mem_map.mp pool
    exact ShiftedCompatibility.common_name a region (List.mem_append_right _ regionMember)

theorem initial_inline (a : EntryInput) (memory : Mem) (ir : Config)
    (started : entryStart SInline.inlineProgram a memory = .ok ir) :
    BufferProvenance.ConfigRegions (· ≠ "$image") ir := by
  apply BufferProvenance.initial _ SInline.inlineProgram a memory ir started
  intro buffer member
  rw [SInline.buffers_eq] at member
  exact entry_buffers a buffer member

theorem reached_inline (a : EntryInput) (memory : Mem) (initial ir : Config) (count : Nat)
    (started : entryStart SInline.inlineProgram a memory = .ok initial)
    (executed : Steps SInline.inlineProgram count initial ir) :
    BufferProvenance.ConfigRegions (· ≠ "$image") ir :=
  BufferProvenance.steps _ SInline.inlineProgram count initial ir (initial_inline a memory initial started) executed

theorem named (ir : Config) (regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir)
    (name : Name) (buffer : Buffer) (lookup : ir.frame.buffer name = .ok buffer) : buffer.region ≠ "$image" :=
  regions.1 buffer (BufferProvenance.buffer_member ir.frame name buffer lookup)

theorem field_bytes (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (ir : Config) (regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir)
    (name : Name) (buffer : Buffer) (field : Field) (address : Addr) (write : Bool) (site : Site)
    (lookup : ir.frame.buffer name = .ok buffer) (nonprivate : buffer.role ≠ .frames)
    (allowed : AccessAllowed SInline.inlineProgram (ShiftedInput.source a) ir.state
      ⟨buffer.region,buffer.role,write,address,field.ty.bytes,site⟩) :
    ∀ byte, byte < field.ty.bytes → Boundary.DataByte a.frames a.imageBase (address+BitVec.ofNat 64 byte) := by
  have allowed : AccessAllowed lexerS3 (ShiftedInput.source a) ir.state
      ⟨buffer.region,buffer.role,write,address,field.ty.bytes,site⟩ := by
    simpa only [AccessAllowed,SInline.regions_eq] using allowed
  exact PublicFootprint.byte a memory target contract entry ir.state _ allowed nonprivate (named ir regions name buffer lookup)

#print axioms reached_inline
#print axioms field_bytes
end SPromote.NoImageBuffer
