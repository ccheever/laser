import SClean.MachineMemory
import SPromote.MemoryFrame

/-!
[inferred] Independently changed private payloads do not affect the public
machine-memory domain. Region separation supplies the frame exclusion, and
actual copy semantics supply the byte-level frame condition.
-- @ref LLP 0002.003#34-producers — preserve public bytes without equating dead private stores.
-/
namespace SClean.PrivateFrame
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem outside (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory) (address : Addr)
    (visible : MachineMemory.Visible a address) : ¬(a.frames.toNat ≤ address.toNat ∧ address.toNat < a.frames.toNat+25904) := by
  obtain ⟨region,member,role,inside⟩ := visible
  have separate := privateFrameRegion_disjoint contract (ReferenceContract.fixed_member a region member) role
  change a.frames.toNat+25904 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ a.frames.toNat at separate
  change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
  omega

theorem copy (domain : Addr → Prop) (frame : Addr) (state : FragmentV1Machine.State)
    (operation : SPromote.CopyMachine.Copy 3238) (frameBase : state.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (outside : ∀ address, domain address → ¬(frame.toNat ≤ address.toNat ∧ address.toNat < frame.toNat+25904)) :
    ∀ address, domain address →
      (Word.exec operation.instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec operation.instruction state).initialized address = state.initialized address := by
  apply SPromote.MemoryFrame.exec_frame domain operation.instruction state
  intro address visible base bytes stores byte bound
  cases operation with
  | store input slot =>
    simp only [SPromote.CopyMachine.Copy.instruction,Arm64.Conformance.stores,List.mem_singleton,
      Arm64.address,Recipe.read_reg,Arm64.Size.bytes,Prod.mk.injEq] at stores
    rcases stores with ⟨rfl,rfl⟩
    change address ≠ state.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte
    rw [frameBase]
    intro same
    apply outside address visible
    rw [same,BitVec.add_assoc,←BitVec.ofNat_add,Lower.add_toNat _ (8*slot.val+byte) (by have := slot.isLt; omega)]
    have := slot.isLt
    omega
  | load destination slot => simp [SPromote.CopyMachine.Copy.instruction,Arm64.Conformance.stores] at stores
  | move destination input => simp [SPromote.CopyMachine.Copy.instruction,Recipe.move,Arm64.Conformance.stores] at stores

theorem pair (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory) (source target : FragmentV1Machine.State)
    (left right : SPromote.CopyMachine.Copy 3238) (sourceBase : source.machine.x 6 = a.frames) (targetBase : target.machine.x 6 = a.frames)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (equal : MachineMemory.EqualOn (MachineMemory.Visible a) source target) :
    MachineMemory.EqualOn (MachineMemory.Visible a) (Word.exec left.instruction source) (Word.exec right.instruction target) :=
  SPromote.MemoryFrame.pair_frame (MachineMemory.Visible a) source target _ _ equal
    (copy _ a.frames source left sourceBase nowrap (outside a memory contract))
    (copy _ a.frames target right targetBase nowrap (outside a memory contract))

#print axioms pair
end SClean.PrivateFrame
