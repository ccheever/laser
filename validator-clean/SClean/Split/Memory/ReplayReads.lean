import SClean.Split.Memory.ReplayState
import SClean.LoadInterpretation
import SClean.ReadRelocation

/-!
[inferred] Source replay compares real bytes on caller regions and separately
compares bounded pool bytes. The caller-region witness remains explicit here.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — do not identify relocated pool bytes with arbitrary equal numerical addresses.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def CallerRange (a : EntryInput) (address : Addr) (bytes : Nat) : Prop :=
  ∃ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a,
    region.NoWrap ∧ region.base.toNat ≤ address.toNat ∧
      address.toNat+bytes ≤ region.base.toNat+region.bytes

theorem caller_bytes (a : EntryInput) (address : Addr) (bytes : Nat)
    (range : CallerRange a address bytes) (byte : Nat) (bound : byte < bytes) :
    MachineMemory.Ordinary a (address+BitVec.ofNat 64 byte) := by
  obtain ⟨region,member,nowrap,lower,upper⟩ := range
  exact ⟨region,member,RegionMemory.region_range region address bytes nowrap lower upper byte bound⟩

theorem caller_read (a : EntryInput) (leftBase rightBase host : Addr) (index : Nat)
    (source target : FragmentV1Machine.State)
    (related : Related a leftBase rightBase host index source target)
    (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (size : Arm64.Size) (base : Fin 31) (offset : Addr)
    (same : source.machine.x base = target.machine.x base)
    (range : CallerRange a (source.machine.x base+offset) size.bytes)
    (classified : SPromote.AccessClass.Classified a.frames leftBase SPromote.Context.proposal.taken
      ⟨true,source.machine.x base+offset,size.bytes⟩) :
    LoadInterpretation.value source.machine size base offset =
      LoadInterpretation.value target.machine size base offset := by
  have outside := SPromote.ProtectedMemory.classified _ _ _ nowrap classified
  unfold LoadInterpretation.value
  rw [←same]
  congr 1
  apply Lower.readLE_congr
  intro byte bound
  exact related.memory _ ⟨caller_bytes a _ _ range byte bound,outside byte bound⟩

theorem private_read (a : EntryInput) (leftBase rightBase host : Addr) (index : Nat)
    (source target : FragmentV1Machine.State)
    (related : Related a leftBase rightBase host index source target)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (slot : Fin 3238)
    (nonlink : 8*slot.val ∉ SPromote.Context.links) :
    source.machine.mem.readLE (a.frames+BitVec.ofNat 64 (8*slot.val)) 8 =
      target.machine.mem.readLE (a.frames+BitVec.ofNat 64 (8*slot.val)) 8 := by
  have outside := SPromote.Scope.direct_slot a.frames 3238 SPromote.Context.links nowrap
    (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
    (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot nonlink
  let region := privateFrameRegion lexerS3 a
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by
    simp [region,SPromote.ShiftedRegions.fixedRegions]
  apply Lower.readLE_congr
  intro byte bound
  have ordinary : MachineMemory.Ordinary a (a.frames+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) := by
    refine ⟨region,member,?_⟩
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    exact RegionMemory.region_range region a.frames 25904 nowrap
      (Nat.le_refl _) (Nat.le_refl _) (8*slot.val+byte) (by have := slot.isLt; omega)
  exact related.memory _ ⟨ordinary,outside byte bound⟩

theorem pool_read (a : EntryInput) (leftBase rightBase host : Addr)
    (source target : FragmentV1Machine.State)
    (related : Related a leftBase rightBase host 4996 source target)
    (leftAddress : source.machine.x 0 = leftBase+35940+source.machine.x 9)
    (rightAddress : target.machine.x 0 = rightBase+35940+target.machine.x 9)
    (bound : (source.machine.x 9).toNat < 309) :
    LoadInterpretation.value source.machine .b 0 0 =
      LoadInterpretation.value target.machine .b 0 0 := by
  have same := related.registers.data 9 (by simp [ignored,show (9 : Fin 31).val = 9 from rfl])
  have equal := related.pool (source.machine.x 9).toNat bound
  have byteEqual : source.machine.mem (source.machine.x 0) = target.machine.mem (target.machine.x 0) := by
    rw [leftAddress,rightAddress,←same]
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using equal
  have single (memory : Mem) (address : Addr) : memory.readLE address 1 = memory address := by
    have one := Showcase.readLE_byte memory address 1 0 (by decide)
    change (memory.readLE address 1).extractLsb' 0 (8*1) = memory (address+0#64) at one
    simpa only [BitVec.extractLsb'_eq_self,BitVec.add_zero] using one
  simp only [LoadInterpretation.value,Arm64.Size.bytes]
  rw [single,single]
  have zeroLeft : source.machine.x 0+(0 : Addr) = source.machine.x 0 := by bv_omega
  have zeroRight : target.machine.x 0+(0 : Addr) = target.machine.x 0 := by bv_omega
  rw [zeroLeft,zeroRight]
  exact congrArg (BitVec.setWidth 64) byteEqual

#print axioms caller_read
#print axioms pool_read
end SClean.Split.Memory.Replay
