import SClean.Split.Safety.TwinMemory
import SPromote.Ghost

/-!
[inferred] Twin saved links share call-site tags while retaining their own
relocated addresses. Initialization is required only on the actual source
load, so arbitrary initial private payloads remain unconstrained.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — carry saved-link provenance through identical source executions.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_links_frame (run : Run) (source other nextSource nextOther : FragmentV1Machine.State)
    (links : twinLinkWords run source other)
    (left : ∀ offset ∈ SPromote.Context.links, ∀ byte, byte < 8 →
      nextSource.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        source.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      nextSource.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        source.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte))
    (right : ∀ offset ∈ SPromote.Context.links, ∀ byte, byte < 8 →
      nextOther.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        other.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)) :
    twinLinkWords run nextSource nextOther := by
  intro offset member initialized
  have ghost : nextSource.initialized (run.a.frames+BitVec.ofNat 64 offset) =
      source.initialized (run.a.frames+BitVec.ofNat 64 offset) := by
    simpa using (left offset member 0 (by decide)).2
  have before := links offset member (ghost.symm.trans initialized)
  have leftWord : nextSource.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (left offset member byte bound).1
  have rightWord : nextOther.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      other.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    exact right offset member
  rw [leftWord,rightWord]
  exact before

theorem twin_links_no_stores (run : Run) (source other : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (links : twinLinkWords run source other)
    (left : Arm64.Conformance.stores instruction source.machine = [])
    (right : Arm64.Conformance.stores instruction other.machine = []) :
    twinLinkWords run (Word.exec instruction source) (Word.exec instruction other) := by
  apply twin_links_frame run source other _ _ links
  · intro offset _ byte _
    exact SPromote.MemoryFrame.no_stores (fun _ => True) instruction source left _ trivial
  · intro offset _ byte _
    exact (SPromote.MemoryFrame.no_stores (fun _ => True) instruction other right _ trivial).1

theorem protected_store_frame (frame : Addr) (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction source.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes)
    (offset : Nat) (member : offset ∈ SPromote.Context.links) (byte : Nat) (bound : byte < 8) :
    (Word.exec instruction source).machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      source.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
    (Word.exec instruction source).initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
      source.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  apply SPromote.MemoryFrame.exec_frame
    (fun address => address = frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) instruction source ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    ((outside address bytes stored) written writtenBound offset member byte bound).symm

theorem twin_links_outside (run : Run) (source other : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (links : twinLinkWords run source other)
    (left : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction source.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes)
    (right : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction other.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes) :
    twinLinkWords run (Word.exec instruction source) (Word.exec instruction other) := by
  apply twin_links_frame run source other _ _ links
  · exact protected_store_frame run.a.frames source instruction left
  · intro offset member byte bound
    exact (protected_store_frame run.a.frames other instruction right offset member byte bound).1

theorem private_store_other_bytes (frame : Addr) (source : FragmentV1Machine.State)
    (input : Fin 31) (slot other : Fin 3238) (different : other ≠ slot)
    (frameBase : source.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (byte : Nat) (bound : byte < 8) :
    (Word.exec (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem
        (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) =
      source.machine.mem (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) ∧
    (Word.exec (.memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) =
      source.initialized (frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) := by
  apply SPromote.MemoryFrame.exec_frame
    (fun address => address = frame+BitVec.ofNat 64 (8*other.val)+BitVec.ofNat 64 byte) _ source ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,Prod.mk.injEq,
    show source.machine.readX 6 true = source.machine.x 6 from rfl,frameBase] at stored
  rcases stored with ⟨rfl,rfl⟩
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    SPromote.PrivateMemory.slot_bytes_disjoint frame 3238 nowrap other slot different byte written bound writtenBound

theorem twin_links_store (run : Run) (source other : FragmentV1Machine.State)
    (slot : Fin 3238) (leftBase : source.machine.x 6 = run.a.frames) (rightBase : other.machine.x 6 = run.a.frames)
    (link : twinWord run (source.machine.x 30) (other.machine.x 30)) (links : twinLinkWords run source other) :
    twinLinkWords run
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source)
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) other) := by
  intro offset member initialized
  by_cases same : offset = 8*slot.val
  · rw [same]
    have left := SPromote.Ghost.spilled_value source.machine (30 : Fin 31) (8*slot.val)
    have right := SPromote.Ghost.spilled_value other.machine (30 : Fin 31) (8*slot.val)
    rw [leftBase,show Recipe.reg (30 : Fin 31) = (30 : Arm64.Reg) from rfl] at left
    rw [rightBase,show Recipe.reg (30 : Fin 31) = (30 : Arm64.Reg) from rfl] at right
    dsimp only [Word.exec]
    rw [left,right]
    exact link
  · have bounds := SPromote.ProtectedMemory.link_bounds offset member
    let query : Fin 3238 := ⟨offset/8,by omega⟩
    have queryOffset : 8*query.val = offset := by dsimp [query]; omega
    have different : query ≠ slot := by
      intro equal
      apply same
      rw [←queryOffset,equal]
    have left := private_store_other_bytes run.a.frames source 30 slot query different leftBase run.entry.frameNoWrap
    have right := private_store_other_bytes run.a.frames other 30 slot query different rightBase run.entry.frameNoWrap
    rw [queryOffset,show Recipe.reg (30 : Fin 31) = (30 : Arm64.Reg) from rfl] at left right
    have ghost : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (run.a.frames+BitVec.ofNat 64 offset) = source.initialized (run.a.frames+BitVec.ofNat 64 offset) := by
      simpa using (left 0 (by decide)).2
    have before := links offset member (ghost.symm.trans initialized)
    have leftWord : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem.readLE
        (run.a.frames+BitVec.ofNat 64 offset) 8 = source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
      apply Lower.readLE_congr
      intro byte bound
      exact (left byte bound).1
    have rightWord : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) other).machine.mem.readLE
        (run.a.frames+BitVec.ofNat 64 offset) 8 = other.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
      apply Lower.readLE_congr
      intro byte bound
      exact (right byte bound).1
    rw [leftWord,rightWord]
    exact before

end SClean.Split.Safety
