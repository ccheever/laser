import SPromote.NoImageBuffer
import SPromote.HomeScope
import SPromote.PrimitiveMemory
import S4Homes.R3.Data.FieldStore

/-!
[inferred] Byte footprints authorize the exact field recipes, including
Boolean-load normalization and every scalar field width.
-- @ref LLP 0002.003#118-s4-the-route — retain public-access scope in actual field load/store traces.
-/
namespace SPromote.FieldScope
open Validator Showcase.FragmentV1 Lower.FragmentV1 Recipe
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem scalar_bytes (ty : Ty) : (scalarSize ty).bytes = ty.bytes := by
  cases ty with
  | bool => rfl
  | int width sign kind => cases width <;> rfl
  | lane128 => rfl

theorem memory (frame code : Addr) (source : FragmentV1Machine.State) (load : Bool) (size : Arm64.Size)
    (rt rn : Fin 31) (offset : Addr)
    (data : ∀ byte, byte < size.bytes → Boundary.DataByte frame code (source.machine.x rn+offset+BitVec.ofNat 64 byte)) :
    AccessClass.Path frame code Context.proposal.taken
      [.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)] source := by
  refine ⟨?_,trivial⟩
  by_cases frameBase : rn.val = 6
  · have equal : rn = (6 : Fin 31) := Fin.ext frameBase
    subst rn
    trivial
  · rw [PrimitiveMemory.definition frame code Context.proposal.taken source load size rt rn offset frameBase]
    intro event member
    rw [MemoryResources.accesses] at member
    have same := List.mem_singleton.mp member
    subst event
    exact Or.inl data

theorem load (frame code : Addr) (source : FragmentV1Machine.State) (ty : Ty) (address : Addr)
    (input : source.machine.x 0 = address)
    (data : ∀ byte, byte < ty.bytes → Boundary.DataByte frame code (address+BitVec.ofNat 64 byte)) :
    AccessClass.Path frame code Context.proposal.taken (fieldLoad ty) source := by
  unfold fieldLoad
  apply (AccessClass.append frame code Context.proposal.taken _ _ source).mpr
  refine ⟨?_,?_⟩
  · rw [compactMemoryAt,directOffset_zero]
    apply memory frame code source true (scalarSize ty) 0 0 0
    simpa [scalar_bytes,input] using data
  · split
    · apply HomeScope.no_access
      intro instruction member state
      simp only [booleanizeB,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> rfl
    · trivial

theorem store (frame code : Addr) (source : FragmentV1Machine.State) (ty : Ty) (address : Addr)
    (input : source.machine.x 1 = address)
    (data : ∀ byte, byte < ty.bytes → Boundary.DataByte frame code (address+BitVec.ofNat 64 byte)) :
    AccessClass.Path frame code Context.proposal.taken (S4Homes.R3.Data.fieldStore ty) source := by
  rw [S4Homes.R3.Data.fieldStore,compactMemoryAt,directOffset_zero]
  apply memory frame code source false (scalarSize ty) 0 1 0
  simpa [scalar_bytes,input] using data

theorem source_load (a : EntryInput) (callerMemory : Mem) (target source : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a callerMemory)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (ir : Config) (regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir)
    (name : Name) (buffer : Buffer) (field : Field) (address : Addr) (site : Site)
    (lookup : ir.frame.buffer name = .ok buffer) (nonprivate : buffer.role ≠ .frames)
    (allowed : AccessAllowed SInline.inlineProgram (ShiftedInput.source a) ir.state
      ⟨buffer.region,buffer.role,false,address,field.ty.bytes,site⟩)
    (input : source.machine.x 0 = address) :
    AccessClass.Path a.frames a.imageBase Context.proposal.taken (fieldLoad field.ty) source :=
  load a.frames a.imageBase source field.ty address input
    (NoImageBuffer.field_bytes a callerMemory target contract entry ir regions name buffer field address false site lookup nonprivate allowed)

theorem source_store (a : EntryInput) (callerMemory : Mem) (target source : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a callerMemory)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (ir : Config) (regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir)
    (name : Name) (buffer : Buffer) (field : Field) (address : Addr) (site : Site)
    (lookup : ir.frame.buffer name = .ok buffer) (nonprivate : buffer.role ≠ .frames)
    (allowed : AccessAllowed SInline.inlineProgram (ShiftedInput.source a) ir.state
      ⟨buffer.region,buffer.role,true,address,field.ty.bytes,site⟩)
    (input : source.machine.x 1 = address) :
    AccessClass.Path a.frames a.imageBase Context.proposal.taken (S4Homes.R3.Data.fieldStore field.ty) source :=
  store a.frames a.imageBase source field.ty address input
    (NoImageBuffer.field_bytes a callerMemory target contract entry ir regions name buffer field address true site lookup nonprivate allowed)

#print axioms source_load
#print axioms source_store
end SPromote.FieldScope
