import SClean.Split.Memory.ReplayReads
import SClean.SafetyShape

/-!
[inferred] Common source stores preserve all ordinary data, while stores of
relocated links preserve the domain outside those link words. Initialization
depends on write addresses and sizes, so it remains independent of payloads.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — maintain source replay memory without equating saved code pointers.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem common_store_memory (a : EntryInput) (source target : FragmentV1Machine.State)
    (memory : ∀ address, CallerData a address → source.machine.mem address = target.machine.mem address)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (address : source.machine.x base = target.machine.x base)
    (value : source.machine.x input = target.machine.x input) :
    ∀ byte, CallerData a byte →
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source).machine.mem byte =
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target).machine.mem byte := by
  intro byte member
  change (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine).mem byte =
    (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target.machine).mem byte
  rw [Recipe.store_offset source.machine size input base offset scalar,
    Recipe.store_offset target.machine size input base offset scalar]
  simp only [address,value]
  exact SPromote.PrivateMemory.common_store (CallerData a) source.machine.mem target.machine.mem
    memory _ _ _ byte member

theorem link_store_frame (a : EntryInput) (source : FragmentV1Machine.State)
    (slot : Fin 3238) (member : 8*slot.val ∈ SPromote.Context.links)
    (frameBase : source.machine.x 6 = a.frames) :
    ∀ address, CallerData a address →
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem address =
        source.machine.mem address ∧
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized address =
        source.initialized address := by
  apply SPromote.MemoryFrame.exec_frame
  intro location visible base bytes stored byte bound
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,
    Prod.mk.injEq,show source.machine.readX 6 true = source.machine.x 6 from rfl,frameBase] at stored
  rcases stored with ⟨rfl,rfl⟩
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using visible.2 (8*slot.val) member byte bound

theorem link_byte_frame (frame : Addr) (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction source.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes)
    (offset : Nat) (member : offset ∈ SPromote.Context.links) (byte : Nat) (bound : byte < 8) :
    (Word.exec instruction source).machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      source.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
    (Word.exec instruction source).initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      source.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  apply SPromote.MemoryFrame.exec_frame
    (fun address => address = frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
    instruction source ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    ((outside address bytes stored) written writtenBound offset member byte bound).symm

theorem link_pairs_outside (frame leftBase rightBase host : Addr)
    (source target : FragmentV1Machine.State) (left right : Arm64.Instr)
    (pairs : LinkPairs frame leftBase rightBase host source target)
    (sourceOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores left source.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes)
    (targetOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores right target.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes) :
    LinkPairs frame leftBase rightBase host (Word.exec left source) (Word.exec right target) := by
  intro offset member initialized
  have first : (Word.exec left source).initialized (frame+BitVec.ofNat 64 offset) =
      source.initialized (frame+BitVec.ofNat 64 offset) := by
    have first := (link_byte_frame frame source left sourceOutside offset member 0 (by decide)).2
    have zero : frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 0 = frame+BitVec.ofNat 64 offset := by bv_omega
    rw [zero] at first
    exact first
  have before := pairs offset member (first.symm.trans initialized)
  have sourceWord : (Word.exec left source).machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (link_byte_frame frame source left sourceOutside offset member byte bound).1
  have targetWord : (Word.exec right target).machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (link_byte_frame frame target right targetOutside offset member byte bound).1
  rw [sourceWord,targetWord]
  exact before

theorem same_store_ghosts (a : EntryInput) (source target : FragmentV1Machine.State)
    (ghosts : ∀ address, MachineMemory.Ordinary a address → source.initialized address = target.initialized address)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (address : source.machine.x base = target.machine.x base) :
    ∀ byte, MachineMemory.Ordinary a byte →
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source).initialized byte =
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target).initialized byte := by
  apply SafetyShape.initialized _ source target _ _ ghosts
  simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,address]

#print axioms link_pairs_outside
#print axioms same_store_ghosts
end SClean.Split.Memory.Replay
