/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/PublicData.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.OrdinaryFootprint
import SPromote.FieldScope
import SClean.Split.Values.Source.FreeRecipes
import SClean.Split.Values.Source.PublicLowering

/-!
[inferred] Actual source public buffers supply byte scope for field recipes.
The generic footprint is discharged from caller placement and buffer provenance.
-- @ref LLP 0002.003#118-s4-the-route — connect public IR accesses to scoped field execution.
-/
namespace SClean.Split.Values.Source.PublicData
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Recipe
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Footprint (frame codeBase : Addr) (p : Program) (a : EntryInput) (ir : Config) : Prop :=
  ∀ (name : Name) (buffer : Buffer) (field : Field) (address : Addr) (write : Bool) (site : Site),
    ir.frame.buffer name = .ok buffer → buffer.role ≠ .frames →
    AccessAllowed p a ir.state ⟨buffer.region,buffer.role,write,address,field.ty.bytes,site⟩ →
    buffer.role ≠ .constant → ∀ byte, byte < field.ty.bytes → SClean.Split.Values.Source.Byte frame codeBase (address+BitVec.ofNat 64 byte)

theorem caller (caller : PublicLowering.Caller) (ir : Config)
    (regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir) :
    Footprint caller.input.frames caller.input.imageBase SInline.inlineProgram caller.sourceInput ir := by
  intro name buffer field address write site lookup nonprivate allowed nonconstant
  exact ordinary_field_bytes caller.input caller.memory caller.initial caller.contract caller.artifact
    ir regions name buffer field address write site lookup nonprivate allowed nonconstant

theorem memory (frame codeBase : Addr) (source : FragmentV1Machine.State) (load : Bool)
    (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (data : ∀ byte, byte < size.bytes → SClean.Split.Values.Source.ReadByte frame codeBase source.machine.pc (source.machine.x rn+offset+BitVec.ofNat 64 byte)) :
    PublicScope.Path frame codeBase [.memory load size (reg rt) (reg rn) (.offset offset)] source := by
  refine ⟨?_,trivial⟩
  change if (reg rn).toNat = 6 ∨ (reg rn).toNat = 16 then True else
    ∀ event ∈ Lower.accesses (.memory load size (reg rt) (reg rn) (.offset offset)) source.machine,
      ∀ byte, byte < event.bytes → SClean.Split.Values.Source.ReadByte frame codeBase source.machine.pc (event.addr+BitVec.ofNat 64 byte)
  split
  · trivial
  · intro event member
    have same : event = ⟨load,source.machine.x rn+offset,size.bytes⟩ := by
      simpa only [Lower.accesses,Arm64.address,read_reg,List.mem_singleton] using member
    subst event
    exact data

theorem load (frame codeBase : Addr) (source : FragmentV1Machine.State) (ty : Ty) (address : Addr)
    (atAddress : source.machine.x 0 = address)
    (data : ∀ byte, byte < ty.bytes → SClean.Split.Values.Source.ReadByte frame codeBase source.machine.pc (address+BitVec.ofNat 64 byte)) :
    PublicScope.Path frame codeBase (fieldLoad ty) source := by
  unfold fieldLoad
  apply (PublicSegments.append frame codeBase _ _ source).mpr
  refine ⟨?_,?_⟩
  · rw [compactMemoryAt,directOffset_zero]
    apply memory frame codeBase source true (scalarSize ty) 0 0 0
    simpa [FieldScope.scalar_bytes,atAddress] using data
  · split
    · apply FreeRecipes.no_access
      intro instruction member state
      simp only [booleanizeB,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> rfl
    · trivial

theorem store (frame codeBase : Addr) (source : FragmentV1Machine.State) (ty : Ty) (address : Addr)
    (atAddress : source.machine.x 1 = address)
    (data : ∀ byte, byte < ty.bytes → SClean.Split.Values.Source.ReadByte frame codeBase source.machine.pc (address+BitVec.ofNat 64 byte)) :
    PublicScope.Path frame codeBase (S4Homes.R3.Data.fieldStore ty) source := by
  rw [S4Homes.R3.Data.fieldStore,compactMemoryAt,directOffset_zero]
  apply memory frame codeBase source false (scalarSize ty) 0 1 0
  simpa [FieldScope.scalar_bytes,atAddress] using data

#print axioms caller
#print axioms load
#print axioms store
end SClean.Split.Values.Source.PublicData
