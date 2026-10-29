import STune.Split.Control.Memory
import STune.Split.Control.MemoryOps
import SClean.Split.Memory.Source.SourceOrigins

/-!
[inferred] Only initialized saved-link slots carry a pointer relation. The
source safety premise makes this relation available at every actual LR load.
-- @ref LLP 0002.003#34-producers — carry code origins through real saved-link memory.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def LinkWords (frame : Addr) (relation : Addr → Addr → Prop)
    (source target : FragmentV1Machine.State) : Prop :=
  ∀ offset ∈ SPromote.Context.links,
    source.initialized (frame+BitVec.ofNat 64 offset) = true →
    relation (source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8)
      (target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8)

theorem initial_link_words (run : Run) (relation : Addr → Addr → Prop) :
    LinkWords run.a.frames relation (Reference.state run.a run.target) run.target := by
  intro offset member initialized
  have bounds := SPromote.ProtectedMemory.link_bounds offset member
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
    have nowrap := run.entry.frameNoWrap
    change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
      (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
    rw [Lower.add_toNat _ offset (by omega)]
    omega
  have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
  change entryInitialized lexerS3 run.a _ = true at initialized
  rw [absent] at initialized
  contradiction

theorem link_words_frame (frame : Addr) (relation : Addr → Addr → Prop)
    (source target nextSource nextTarget : FragmentV1Machine.State)
    (words : LinkWords frame relation source target)
    (left : ∀ offset ∈ SPromote.Context.links, ∀ byte, byte < 8 →
      nextSource.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        source.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      nextSource.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        source.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte))
    (right : ∀ offset ∈ SPromote.Context.links, ∀ byte, byte < 8 →
      nextTarget.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        target.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)) :
    LinkWords frame relation nextSource nextTarget := by
  intro offset member initialized
  have first : nextSource.initialized (frame+BitVec.ofNat 64 offset) = source.initialized (frame+BitVec.ofNat 64 offset) := by
    simpa using (left offset member 0 (by decide)).2
  have known := words offset member (first.symm.trans initialized)
  have sourceMemory : nextSource.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (left offset member byte bound).1
  have targetMemory : nextTarget.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact right offset member byte bound
  rw [sourceMemory,targetMemory]
  exact known

theorem link_slot_frame (frame : Addr) (state : FragmentV1Machine.State) (instruction : Instr)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes)
    (offset : Nat) (member : offset ∈ SPromote.Context.links) (byte : Nat) (bound : byte < 8) :
    (Word.exec instruction state).machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      state.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
    (Word.exec instruction state).initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      state.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  apply SPromote.MemoryFrame.exec_frame (fun address => address = frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
    instruction state ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    ((outside address bytes stored) written writtenBound offset member byte bound).symm

theorem link_store_other (frame : Addr) (state : FragmentV1Machine.State) (slot : Fin 3238)
    (frameBase : state.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (offset : Nat) (member : offset ∈ SPromote.Context.links) (different : offset ≠ 8*slot.val)
    (byte : Nat) (bound : byte < 8) :
    (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).machine.mem
      (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = state.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
    (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state).initialized
      (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = state.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  have bounds := SPromote.ProtectedMemory.link_bounds offset member
  let other : Fin 3238 := ⟨offset/8,by omega⟩
  have numeric : 8*other.val = offset := by dsimp only [other]; omega
  have distinct : other ≠ slot := by intro same; exact different (by rw [←numeric,same])
  apply SPromote.MemoryFrame.exec_frame (fun address => address = frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
    _ state ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
    show state.machine.readX 6 true = state.machine.x 6 from rfl,frameBase] at stored
  rcases stored with ⟨rfl,rfl⟩
  rw [←numeric]
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    SPromote.PrivateMemory.slot_bytes_disjoint frame 3238 nowrap other slot distinct byte written bound writtenBound

theorem link_words_store (frame : Addr) (relation : Addr → Addr → Prop)
    (source target : FragmentV1Machine.State) (slot : Fin 3238)
    (leftBase : source.machine.x 6 = frame) (rightBase : target.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64) (words : LinkWords frame relation source target)
    (link : relation (source.machine.x 30) (target.machine.x 30)) :
    LinkWords frame relation
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  intro offset member initialized
  by_cases hit : offset = 8*slot.val
  · rw [hit]
    have left := SPromote.Ghost.spilled_value source.machine (30 : Fin 31) (8*slot.val)
    have right := SPromote.Ghost.spilled_value target.machine (30 : Fin 31) (8*slot.val)
    rw [leftBase] at left
    rw [rightBase] at right
    change relation ((Arm64.exec _ source.machine).mem.readLE _ 8) ((Arm64.exec _ target.machine).mem.readLE _ 8)
    rw [show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl] at left right
    rw [left,right]
    exact link
  · have first : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (frame+BitVec.ofNat 64 offset) = source.initialized (frame+BitVec.ofNat 64 offset) := by
      simpa using (link_store_other frame source slot leftBase nowrap offset member hit 0 (by decide)).2
    have known := words offset member (first.symm.trans initialized)
    have left : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem.readLE
        (frame+BitVec.ofNat 64 offset) 8 = source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
      apply Lower.readLE_congr
      intro byte bound
      exact (link_store_other frame source slot leftBase nowrap offset member hit byte bound).1
    have right : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target).machine.mem.readLE
        (frame+BitVec.ofNat 64 offset) 8 = target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
      apply Lower.readLE_congr
      intro byte bound
      exact (link_store_other frame target slot rightBase nowrap offset member hit byte bound).1
    rw [left,right]
    exact known

end STune.Split.Control
