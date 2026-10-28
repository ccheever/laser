/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataFieldLoad.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicData
import S4Homes.Recipe.Data.FieldLoad

/-!
[inferred] Strengthen the actual field recipe with public byte scope. Value,
safety and complete home-relation arguments are reused from existing lowering.
-- @ref LLP 0002.003#34-producers — retain public access provenance through scalar field execution.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem field_load (scopeFrame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : DataRel p image a ir s) (ty : Ty) (scalar : ty ≠ .lane128) (addr : Addr)
    (region : Name) (role : BufferRole) (site : Site)
    (allowed : Showcase.FragmentV1.AccessAllowed p a ir.state ⟨region, role, false, addr, ty.bytes, site⟩)
    (nonprivate : role ≠ .frames) (address : s.machine.x 0 = addr) (start : Nat)
    (slice : S4Homes.Recipe.Data.CodeSlice image (Validator.Lower.FragmentV1.Recipe.fieldLoad ty) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (publicBytes : ∀ byte, byte < ty.bytes → SClean.Split.Values.Source.ReadByte scopeFrame codeBase s.machine.pc (addr+BitVec.ofNat 64 byte)) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ DataRel p image a ir t ∧
      t.machine.x 0 = valueBits (ty.read ir.state.mem addr) ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (start+4*(Validator.Lower.FragmentV1.Recipe.fieldLoad ty).length) := by
  have scratch := S4Homes.Recipe.Data.Scratch.fieldLoad ty scalar
  have snapshot : s.entry.input = a := by obtain ⟨_, related⟩ := data; exact related.snapshot.1
  obtain ⟨segment, related⟩ := scratch.execute static data (slice.located scratch.linear snapshot pc)
    (S4Homes.Recipe.Data.fieldLoad_safe data ty scalar addr region role site allowed nonprivate address)
  refine ⟨_,⟨_,rfl,slice.located scratch.linear snapshot pc,
    S4Homes.Recipe.Data.fieldLoad_safe data ty scalar addr region role site allowed nonprivate address,
    PublicData.load scopeFrame codeBase s ty addr address publicBytes⟩,related,?_,?_⟩
  · rw [Word.execute_machine]
    exact fieldLoad_source_value data ty addr region role site allowed nonprivate scalar address
  · rw [Word.execute_machine, linear_pc _ _ scratch.linear, pc, BitVec.ofNat_add, BitVec.add_assoc]

#print axioms field_load
end SClean.Split.Values.Source.ScopedData
