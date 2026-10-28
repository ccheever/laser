import SClean.Split.Memory.ReplayPure
import SClean.Split.Memory.Source.SourceOrigins
import SClean.PoolBytes

/-!
[inferred] Source replay has no cleanup liveness problem: all ordinary data
bytes and registers agree. Saved links retain origins; the pool-address
corridor temporarily excludes only its two pointer registers.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — separate relocated code pointers from common caller memory.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ignored (index register : Nat) : Prop :=
  register = 30 ∨ (register = 1 ∧ 4995 ≤ index ∧ index ≤ 5000) ∨
    (register = 0 ∧ index = 4996)

def CodeTag (tag : Nat) : Prop := tag = 0 ∨
  ∃ index, index < 8985 ∧ (∃ offset, Position.source index = .branch true offset) ∧ tag = index+1

def Tagged (leftBase rightBase host left right : Addr) : Prop :=
  ∃ tag, CodeTag tag ∧ left = ControlExecution.origin leftBase host tag ∧
    right = ControlExecution.origin rightBase host tag

theorem tagged_source (leftBase rightBase host left right : Addr)
    (tagged : Tagged leftBase rightBase host left right) : Source.SourceReturn leftBase host left := by
  obtain ⟨tag,allowed,leftEq,_rightEq⟩ := tagged
  rcases allowed with zero | ⟨index,bound,call,rfl⟩
  · subst tag
    exact Or.inl leftEq
  · exact Or.inr ⟨index,bound,call,by
      simpa only [ControlExecution.origin,show index+1 ≠ 0 by omega,↓reduceIte] using leftEq⟩

def CallerData (a : EntryInput) (address : Addr) : Prop :=
  MachineMemory.Ordinary a address ∧ SPromote.PrivateMemory.Outside a.frames SPromote.Context.links address

def LinkPairs (frame leftBase rightBase host : Addr)
    (source target : FragmentV1Machine.State) : Prop :=
  ∀ offset ∈ SPromote.Context.links,
    source.initialized (frame+BitVec.ofNat 64 offset) = true →
      Tagged leftBase rightBase host
        (source.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8)
        (target.machine.mem.readLE (frame+BitVec.ofNat 64 offset) 8)

structure Related (a : EntryInput) (leftBase rightBase host : Addr) (index : Nat)
    (source target : FragmentV1Machine.State) : Prop where
  sourcePC : source.machine.pc = leftBase+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = rightBase+BitVec.ofNat 64 (4*index)
  sourceBase : source.machine.x 6 = a.frames
  targetBase : target.machine.x 6 = a.frames
  registers : Registers (ignored index) source.machine target.machine
  memory : ∀ address, CallerData a address → source.machine.mem address = target.machine.mem address
  ghosts : ∀ address, MachineMemory.Ordinary a address → source.initialized address = target.initialized address
  link : Tagged leftBase rightBase host (source.machine.x 30) (target.machine.x 30)
  words : LinkPairs a.frames leftBase rightBase host source target
  pool : ∀ byte, byte < 309 →
    source.machine.mem (leftBase+35940+BitVec.ofNat 64 byte) =
      target.machine.mem (rightBase+35940+BitVec.ofNat 64 byte)

theorem replay_initial (run : Run) (base : Nat) (space : ReferenceEntry.Space run.a base run.target) :
    Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 base) (run.target.machine.x 30) 0
      (ReferenceEntry.state run.a run.base run.target) (ReferenceEntry.state run.a base run.target) := by
  have left := MachineMemory.ordinary_entry run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space
  have right := MachineMemory.ordinary_entry run.a base run.memory run.target
    run.contract run.machine run.entry space
  have leftContract := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry run.space
  have rightContract := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry space
  have frameBase : run.target.machine.x 6 = run.a.frames := run.machine.2.2.2.2.2.2.2.2
  refine ⟨by simp [ReferenceEntry.state,ReferenceEntry.raw,lift],
    by simp [ReferenceEntry.state,ReferenceEntry.raw,lift],frameBase,frameBase,
    ⟨fun _ _ => rfl,rfl,rfl⟩,?_,?_,⟨0,Or.inl rfl,rfl,rfl⟩,?_,?_⟩
  · intro address member
    exact (left address member.1).1.trans (right address member.1).1.symm
  · intro address member
    exact (left address member).2.trans (right address member).2.symm
  · intro offset member initialized
    have bounds := SPromote.ProtectedMemory.link_bounds offset member
    have inside : (privateFrameRegion lexerS3 (ReferenceEntry.input run.a run.base)).Contains
        (run.a.frames+BitVec.ofNat 64 offset) := by
      change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
        (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
      rw [Lower.add_toNat _ offset (by have := frame_nowrap run; omega)]
      omega
    have uninitialized := Source.entry_frame_uninitialized (ReferenceEntry.input run.a run.base)
      _ leftContract _ inside
    change entryInitialized lexerS3 (ReferenceEntry.input run.a run.base) _ = true at initialized
    rw [uninitialized] at initialized
    contradiction
  · intro byte bound
    exact (PoolBytes.reference run.a run.base run.memory _ run.target run.contract leftContract run.entry byte bound).trans
      (PoolBytes.reference run.a base run.memory _ run.target run.contract rightContract run.entry byte bound).symm

#print axioms replay_initial
end SClean.Split.Memory.Replay
