import SShape.Split.Safety.NewlineExec

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transfer the guarded descriptor and cursor-byte loads with their complete actual access evidence.
namespace SShape.Split.Safety.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Control (readByte)
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

structure LoadEvidence (run : Run) (source : FragmentV1Machine.State) : Prop where
  descriptorSafe : ∀ event ∈ Lower.accesses descriptorLoad (Word.execute oldGuard source).machine,
    AccessAllowed (Word.execute oldGuard source) event
  byteSafe : ∀ event ∈ Lower.accesses oldByteLoad (Word.execute oldBeforeByte source).machine,
    AccessAllowed (Word.execute oldBeforeByte source) event
  descriptorDomain : Monitor.Primitive run.a descriptorLoad (Word.execute oldGuard source)
  byteDomain : Monitor.Primitive run.a oldByteLoad (Word.execute oldBeforeByte source)

structure LoadsAgree (run : Run) (source target : FragmentV1Machine.State) : Prop where
  descriptors : descriptor source.machine = descriptor target.machine
  bytes : byte source.machine = byte target.machine
  descriptorSafe : ∀ event ∈ Lower.accesses descriptorLoad (Word.execute newGuard target).machine,
    AccessAllowed (Word.execute newGuard target) event
  byteSafe : ∀ event ∈ Lower.accesses newByteLoad (Word.execute newBeforeByte target).machine,
    AccessAllowed (Word.execute newBeforeByte target) event

theorem loads_agree (run : Run) (source target : FragmentV1Machine.State)
    (related : Related run 76 source target) (evidence : LoadEvidence run source) : LoadsAgree run source target := by
  have cursor : source.machine.x 13 = target.machine.x 13 := related.values.1 13 (by decide +kernel)
  have first := heap_read_frames run source target oldGuard newGuard related.heap old_guard_frames new_guard_frames
  have second := heap_read_frames run source target oldBeforeByte newBeforeByte related.heap old_before_frames new_before_frames
  have oldFrame := frameOnly_frame oldGuard source old_guard_frames
  have newFrame := frameOnly_frame newGuard target new_guard_frames
  have oldBeforeFrame := frameOnly_frame oldBeforeByte source old_before_frames
  have newBeforeFrame := frameOnly_frame newBeforeByte target new_before_frames
  have descriptorAddress : (address (Word.execute oldGuard source).machine (6#5) (.offset 19616#64)).1 =
      (address (Word.execute newGuard target).machine (6#5) (.offset 19616#64)).1 := by
    rw [old_descriptor_address,new_descriptor_address,related.heap.sourceBase,related.heap.targetBase]
  have descriptorSafe := STune.Split.Safety.memory_safe _ _ true .x (1#5) (6#5) (1#5) (6#5)
    (.offset 19616#64) (.offset 19616#64) (first.regions _ _ _) first.ghosts descriptorAddress evidence.descriptorSafe
  have domain := evidence.descriptorDomain
  simp only [Monitor.Primitive,descriptorLoad,show (1#5) ≠ (30 : Reg) by decide +kernel,↓reduceIte] at domain
  have descriptorBytes := STune.Split.Control.read_bytes (readByte run.a) _ _ first.bytes
    (address (Word.execute oldGuard source).machine (6#5) (.offset 19616#64)).1 8 (domain.1 trivial)
  rw [descriptorAddress] at descriptorBytes
  have descriptors : descriptor source.machine = descriptor target.machine := by
    rw [new_descriptor_address,oldFrame.memory,newFrame.memory] at descriptorBytes
    have bases : source.machine.x 6 = target.machine.x 6 := related.heap.sourceBase.trans related.heap.targetBase.symm
    simpa only [descriptor,bases] using descriptorBytes
  have byteAddress : (address (Word.execute oldBeforeByte source).machine (1#5) (.reg (13#5) .uxtx 0)).1 =
      (address (Word.execute newBeforeByte target).machine (1#5) (.reg (13#5) .uxtx 0)).1 := by
    rw [old_byte_address,new_byte_address,descriptors,cursor]
  have byteSafe := STune.Split.Safety.memory_safe _ _ true .b (3#5) (1#5) (0#5) (1#5)
    (.reg (13#5) .uxtx 0) (.reg (13#5) .uxtx 0) (second.regions _ _ _) second.ghosts byteAddress evidence.byteSafe
  have domain := evidence.byteDomain
  simp only [Monitor.Primitive,oldByteLoad,show (3#5) ≠ (30 : Reg) by decide +kernel,↓reduceIte] at domain
  have bytes := STune.Split.Control.read_bytes (readByte run.a) _ _ second.bytes
    (address (Word.execute oldBeforeByte source).machine (1#5) (.reg (13#5) .uxtx 0)).1 1 (domain.1 trivial)
  have byteEqual : byte source.machine = byte target.machine := by
    rw [old_byte_address,oldBeforeFrame.memory,newBeforeFrame.memory] at bytes
    simpa only [byte,descriptors,cursor] using congrArg (BitVec.setWidth 64) bytes
  exact ⟨descriptors,byteEqual,descriptorSafe,byteSafe⟩

end SShape.Split.Safety.Newline
