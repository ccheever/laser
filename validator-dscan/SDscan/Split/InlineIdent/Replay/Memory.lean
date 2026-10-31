import SDscan.Split.InlineIdent.Replay.Homes
import SPromote.MemoryFrame
import STune.Split.Control.Memory

/-! [inferred] Compare retained data bytes and only the demanded private spill words.
-- @ref LLP 0002.003#34-producers — dead scalar result homes may differ without changing visible memory.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

def ReplayByte (a : EntryInput) (address : Addr) : Prop :=
  SClean.MachineMemory.Ordinary a address ∨
    ∃ byte, byte < 312 ∧ address = a.imageBase+24108+BitVec.ofNat 64 byte

def ReplayRetained (a : EntryInput) (address : Addr) : Prop :=
  ReplayByte a address ∧ SPromote.PrivateMemory.Outside a.frames replayData.homes address

def ReplayHomeLive (bits offset : Nat) : Prop :=
  bits.testBit (64+replayData.homes.findIdx (· == offset)) = true

structure ReplayMemory (a : EntryInput) (bits : Nat) (source target : FragmentV1Machine.State) : Prop where
  retained : SPromote.MemoryFrame.EqualOn (ReplayRetained a) source target
  homes : ∀ offset ∈ replayData.homes, ReplayHomeLive bits offset →
    ∀ byte, byte < 8 →
      source.machine.mem (a.frames+BitVec.ofNat 64 (offset+byte)) =
        target.machine.mem (a.frames+BitVec.ofNat 64 (offset+byte)) ∧
      source.initialized (a.frames+BitVec.ofNat 64 (offset+byte)) =
        target.initialized (a.frames+BitVec.ofNat 64 (offset+byte))

theorem replay_read_retained (a : EntryInput) (bits : Nat) (source target : FragmentV1Machine.State)
    (related : ReplayMemory a bits source target) (address : Addr) (width : Nat)
    (inside : ∀ byte, byte < width → ReplayByte a (address+BitVec.ofNat 64 byte))
    (outside : SPromote.Scope.Outside a.frames replayData.homes address width) :
    source.machine.mem.readLE address width = target.machine.mem.readLE address width := by
  apply Lower.readLE_congr
  intro byte bound
  exact (related.retained _ ⟨inside byte bound,by
    intro offset member k kBound
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using outside byte bound offset member k kBound⟩).1

theorem replay_read_home (a : EntryInput) (bits : Nat) (source target : FragmentV1Machine.State)
    (related : ReplayMemory a bits source target) (offset : Nat) (member : offset ∈ replayData.homes)
    (needed : ReplayHomeLive bits offset) :
    source.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 =
      target.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 := by
  apply Lower.readLE_congr
  intro byte bound
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using (related.homes offset member needed byte bound).1

#print axioms replay_read_retained
#print axioms replay_read_home
end SDscan.Split.InlineIdent
