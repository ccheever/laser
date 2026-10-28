import SClean.Split.Safety.ShadowContract
import SClean.Split.Safety.TwinPermission
import SClean.Split.Safety.TwinForms

/-!
[inferred] The twin relation permits separately relocated saved links and
pool temporaries, while ordinary data bytes and scalar inputs stay common.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the provenance needed to intersect real source permissions.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def twinDomain (run : Run) (address : Addr) : Prop :=
  MachineMemory.Ordinary run.a address ∧ SPromote.PrivateMemory.Outside run.a.frames SPromote.Context.links address

def twinWord (run : Run) (left right : Addr) : Prop := ∃ tag,
  left = ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30) tag ∧
    right = ControlExecution.origin (BitVec.ofNat 64 (shadowBase run)) (run.target.machine.x 30) tag

def twinLinkWords (run : Run) (source other : FragmentV1Machine.State) : Prop :=
  ∀ offset ∈ SPromote.Context.links,
    source.initialized (run.a.frames+BitVec.ofNat 64 offset) = true →
    twinWord run (source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8)
      (other.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8)

structure TwinRelated (run : Run) (index : Nat) (source other : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (ReferenceEntry.state run.a run.base run.target).entry
  otherEntry : other.entry = (shadow run).entry
  sourceBase : source.machine.x 6 = run.a.frames
  otherBase : other.machine.x 6 = run.a.frames
  registers : ∀ register : Fin 31, register.val ∈ twinLive index → source.machine.x register = other.machine.x register
  flags : source.machine.flags = other.machine.flags
  stack : source.machine.sp = other.machine.sp
  link : twinWord run (source.machine.x 30) (other.machine.x 30)
  links : twinLinkWords run source other
  memory : MachineMemory.EqualOn (twinDomain run) source other
  pool : ∀ byte, byte < 309 →
    source.machine.mem (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) =
      other.machine.mem (BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte)
  poolBase : index = 4995 →
    source.machine.x 1 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940 ∧
      other.machine.x 1 = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940
  poolAddress : index = 4996 →
    source.machine.x 0 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+source.machine.x 9 ∧
      other.machine.x 0 = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940+other.machine.x 9

theorem twin_initial_memory (run : Run) :
    MachineMemory.EqualOn (twinDomain run) (ReferenceEntry.state run.a run.base run.target) (shadow run) := by
  intro address member
  have left := MachineMemory.ordinary_entry run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space address member.1
  obtain ⟨region,regionMember,inside⟩ := member.1
  have bytes := shadow_preserve run region regionMember address inside
  have ghosts := InitialGhost.reference run.a (shadowBase run) run.memory run.target run.contract
    (shadow_contract run) region regionMember address inside
  have targetInitialized : run.target.initialized = entryInitialized lexerS3 run.a := run.machine.2.1
  refine ⟨left.1.trans bytes.symm,left.2.trans ?_⟩
  rw [targetInitialized]
  exact ghosts.symm

theorem source_frame_uninitialized (run : Run) (offset : Nat) (bound : offset < 25904) :
    (ReferenceEntry.state run.a run.base run.target).initialized (run.a.frames+BitVec.ofNat 64 offset) = false := by
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
    have nowrap : run.a.frames.toNat+25904 ≤ 2^64 := run.entry.frameNoWrap
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
      (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
    rw [Lower.add_toNat _ offset (by omega)]
    omega
  have equal := initial_ghosts run _ ⟨privateFrameRegion lexerS3 run.a,
    by simp [SPromote.ShiftedRegions.fixedRegions],inside⟩
  have canonical : run.target.initialized = entryInitialized lexerS3 run.a := run.machine.2.1
  rw [equal,canonical]
  exact entry_frame_uninitialized run.a run.memory run.contract _ inside

theorem twin_initial_pool (run : Run) (byte : Nat) (bound : byte < 309) :
    (ReferenceEntry.state run.a run.base run.target).machine.mem
        (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) =
      (shadow run).machine.mem (BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) := by
  have actual := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  have contract := ReferenceContract.admitted run.a run.memory run.target run.contract run.machine run.entry run.space
  have left := PoolBytes.reference run.a run.base run.target.machine.mem _ run.target actual contract run.entry byte bound
  have right := PoolBytes.reference run.a (shadowBase run) run.target.machine.mem _ run.target actual (shadow_contract run) run.entry byte bound
  exact left.trans right.symm

theorem twin_initial (run : Run) :
    TwinRelated run 0 (ReferenceEntry.state run.a run.base run.target) (shadow run) := by
  have frameBase : run.target.machine.x 6 = run.a.frames := run.machine.2.2.2.2.2.2.2.2
  refine ⟨rfl,rfl,frameBase,frameBase,?_,rfl,rfl,?_,?_,twin_initial_memory run,twin_initial_pool run,?_,?_⟩
  · intro register _
    rfl
  · exact ⟨0,rfl,rfl⟩
  · intro offset member initialized
    have bounds := SPromote.ProtectedMemory.link_bounds offset member
    rw [source_frame_uninitialized run offset (by omega)] at initialized
    contradiction
  · intro impossible
    omega
  · intro impossible
    omega

end SClean.Split.Safety
