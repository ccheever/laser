import SClean.Split.Memory.Source.SourceForm
import SClean.Split.Memory.Source.InitialGhost
import SClean.Boundary
import SClean.ClassifiedOrigins
import SPromote.Ghost

/-!
[observed] Adapted source-only helper from the concurrent sc-clean-safety
lane (local worktree, 2026-10-28). [inferred] Independently checked here for
the memory proof; no other lane row or row proof is imported.

[inferred] A coarse source-only origin invariant tracks initialized link
words. Uninitialized caller frame bytes impose no condition on their payload.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify source return provenance without assuming target execution.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def SourceReturn (base host value : Addr) : Prop :=
  value = host ∨ ∃ index, index < 8985 ∧
    (∃ offset, Position.source index = .branch true offset) ∧
    value = base+BitVec.ofNat 64 (4*(index+1))

def SourceLinkWords (frame base host : Addr) (source : FragmentV1Machine.State) : Prop :=
  ∀ offset ∈ SPromote.Context.links,
    source.initialized (frame+BitVec.ofNat 64 offset) = true →
    SourceReturn base host (source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8)

structure SourceOrigins (frame base host : Addr) (source : FragmentV1Machine.State) : Prop where
  frameBase : source.machine.x 6 = frame
  link : SourceReturn base host (source.machine.x 30)
  words : SourceLinkWords frame base host source

theorem entry_frame_uninitialized (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (address : Addr)
    (inside : (privateFrameRegion lexerS3 a).Contains address) :
    entryInitialized lexerS3 a address = false := by
  apply Bool.eq_false_iff.mpr
  intro initialized
  obtain ⟨region,member,accepted⟩ := List.any_eq_true.mp initialized
  simp only [Bool.and_eq_true,Bool.not_eq_true',decide_eq_true_eq] at accepted
  have different : privateFrameRegion lexerS3 a ≠ region := by
    intro equal
    have writable : region.writable = true := by rw [←equal]; rfl
    rw [writable] at accepted
    cases accepted.1.1
  have compatible := contract.2.2.2.2.2.2.2.1 _ (privateFrameRegion_mem lexerS3 a) region member different
  have separate : (privateFrameRegion lexerS3 a).Disjoint region := by
    rcases compatible with separate | imagePool | imagePool
    · exact separate
    · have impossible := imagePool.2.1
      contradiction
    · have impossible := imagePool.2.2.1
      contradiction
  change (privateFrameRegion lexerS3 a).base.toNat ≤ address.toNat ∧
    address.toNat < (privateFrameRegion lexerS3 a).base.toNat+(privateFrameRegion lexerS3 a).bytes at inside
  unfold Region.Disjoint at separate
  omega

theorem source_origins_initial (run : Run) :
    SourceOrigins run.a.frames (BitVec.ofNat 64 run.base) (run.target.machine.x 30)
      (ReferenceEntry.state run.a run.base run.target) := by
  have initial := Boundary.initial run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space
  refine ⟨initial.sourceBase,Or.inl rfl,?_⟩
  intro offset member initialized
  have bounds := SPromote.ProtectedMemory.link_bounds offset member
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
    have nowrap : run.a.frames.toNat+25904 ≤ 2^64 := run.entry.frameNoWrap
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
      (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
    rw [Lower.add_toNat _ offset (by omega)]
    omega
  have targetFalse : run.target.initialized (run.a.frames+BitVec.ofNat 64 offset) = false := by
    have canonical : run.target.initialized = entryInitialized lexerS3 run.a := run.machine.2.1
    rw [canonical]
    exact entry_frame_uninitialized run.a run.memory run.contract _ inside
  have equal := initial_ghosts run _ ⟨privateFrameRegion lexerS3 run.a,
    by simp [SPromote.ShiftedRegions.fixedRegions],inside⟩
  rw [equal,targetFalse] at initialized
  contradiction

theorem link_words_frame (frame base host : Addr) (source target : FragmentV1Machine.State)
    (words : SourceLinkWords frame base host source)
    (equal : ∀ offset ∈ SPromote.Context.links, ∀ byte, byte < 8 →
      target.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        source.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
      target.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
        source.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)) :
    SourceLinkWords frame base host target := by
  intro offset member initialized
  have first : target.initialized (frame+BitVec.ofNat 64 offset) =
      source.initialized (frame+BitVec.ofNat 64 offset) := by
    simpa using (equal offset member 0 (by decide)).2
  have before := words offset member (first.symm.trans initialized)
  have memory : target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 =
      source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
    apply Lower.readLE_congr
    intro byte bound
    exact (equal offset member byte bound).1
  rw [memory]
  exact before

theorem link_words_no_stores (frame base host : Addr) (source : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (words : SourceLinkWords frame base host source)
    (empty : Arm64.Conformance.stores instruction source.machine = []) :
    SourceLinkWords frame base host (Word.exec instruction source) := by
  apply link_words_frame frame base host source _ words
  intro offset _ byte _
  exact SPromote.MemoryFrame.no_stores (fun _ => True) instruction source empty _ trivial

theorem link_words_outside (frame base host : Addr) (source : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (words : SourceLinkWords frame base host source)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction source.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes) :
    SourceLinkWords frame base host (Word.exec instruction source) := by
  apply link_words_frame frame base host source _ words
  intro offset member byte bound
  apply SPromote.MemoryFrame.exec_frame
    (fun address => address = frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
    instruction source ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
    ((outside address bytes stored) written writtenBound offset member byte bound).symm

theorem link_words_private_store (frame base host : Addr) (source : FragmentV1Machine.State)
    (slot : Fin 3238) (frameBase : source.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (words : SourceLinkWords frame base host source)
    (link : SourceReturn base host (source.machine.x 30)) :
    SourceLinkWords frame base host
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source) := by
  intro offset member initialized
  by_cases same : offset = 8*slot.val
  · rw [same]
    have memory := SPromote.Ghost.spilled_value source.machine (30 : Fin 31) (8*slot.val)
    rw [frameBase] at memory
    rw [show Recipe.reg (30 : Fin 31) = (30 : Arm64.Reg) from rfl] at memory
    change SourceReturn base host ((Arm64.exec _ source.machine).mem.readLE _ 8)
    rw [memory]
    exact link
  · have bounds := SPromote.ProtectedMemory.link_bounds offset member
    let other : Fin 3238 := ⟨offset/8,by omega⟩
    have otherOffset : 8*other.val = offset := by dsimp [other]; omega
    have different : other ≠ slot := by
      intro equal
      apply same
      rw [←otherOffset,equal]
    have preserved : ∀ byte, byte < 8 →
        (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem
          (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
            source.machine.mem (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) ∧
        (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
          (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
            source.initialized (frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
      intro byte bound
      apply SPromote.MemoryFrame.exec_frame
        (fun address => address = frame+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)
        _ source ?_ _ rfl
      intro location sameLocation address bytes stored written writtenBound
      subst location
      simp only [Arm64.Conformance.stores,Arm64.address,Arm64.Size.bytes,List.mem_singleton,
        Prod.mk.injEq,show source.machine.readX 6 true = source.machine.x 6 from rfl,frameBase] at stored
      rcases stored with ⟨rfl,rfl⟩
      rw [←otherOffset]
      simpa only [BitVec.ofNat_add,BitVec.add_assoc] using
        SPromote.PrivateMemory.slot_bytes_disjoint frame 3238 nowrap other slot different
          byte written bound writtenBound
    have first : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).initialized
        (frame+BitVec.ofNat 64 offset) = source.initialized (frame+BitVec.ofNat 64 offset) := by
      simpa using (preserved 0 (by decide)).2
    have before := words offset member (first.symm.trans initialized)
    have memory : (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source).machine.mem.readLE
        (frame+BitVec.ofNat 64 offset) 8 = source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
      apply Lower.readLE_congr
      intro byte bound
      exact (preserved byte bound).1
    rw [memory]
    exact before

end SClean.Split.Memory.Source
