import SClean.InitialValues
import SClean.InitialOrigins
import SClean.PoolBytes
import SClean.PositionSound

/-!
[inferred] Concrete active-state invariant for the cleanup simulation. Live
values and link origins are separate; public memory excludes frames; frame
initialization is retained independently of dead payload values; canonical
pools retain separate bases and initialized byte correspondence.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — specify and initialize the actual cleanup machine relation.
-/
namespace SClean.Boundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Related (a : EntryInput) (base : Nat) (host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) : Prop where
  valid : Demand.valid context index = true
  linkReachable : (Links.atRow context index).reachable = true
  sourcePC : source.machine.pc = BitVec.ofNat 64 base+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = a.imageBase+BitVec.ofNat 64 (4*Position.point index)
  sourceBase : source.machine.x 6 = a.frames
  targetBase : target.machine.x 6 = a.frames
  stack : source.machine.sp = target.machine.sp
  live : ∀ q ∈ (Demand.rowAt context index).live, Interpretation.valid q = true →
    Interpretation.view a.frames source.machine q = Interpretation.view a.frames target.machine q
  memory : MachineMemory.EqualOn (MachineMemory.Visible a) source target
  frameInitialized : ∀ offset, offset < 25904 → source.initialized (a.frames+BitVec.ofNat 64 offset) = target.initialized (a.frames+BitVec.ofNat 64 offset)
  sourceRegions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input a base)
  targetRegions : target.entry.regions = entryRegions lexerS3 a
  sourceOrigins : LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 base) host) a.frames (Links.atRow context index) source.machine
  targetOrigins : LinksSound.Holds (ControlExecution.targetOrigin a.imageBase host) a.frames (Links.atRow context index) target.machine
  sourcePoolNoWrap : (BitVec.ofNat 64 base+BitVec.ofNat 64 35940).toNat+309 ≤ 2^64
  targetPoolNoWrap : (a.imageBase+BitVec.ofNat 64 24108).toNat+309 ≤ 2^64
  pool : ∀ i, i < 309 →
    source.machine.mem (BitVec.ofNat 64 base+BitVec.ofNat 64 35940+BitVec.ofNat 64 i) = target.machine.mem (a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) ∧
    source.initialized (BitVec.ofNat 64 base+BitVec.ofNat 64 35940+BitVec.ofNat 64 i) = true ∧
    target.initialized (a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) = true

theorem root_valid : Demand.valid 0 0 = true := by decide +kernel

theorem initial (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) (space : ReferenceEntry.Space a base target) :
    Related a base (target.machine.x 30) 0 0 (ReferenceEntry.state a base target) target := by
  have actualContract := SPromote.ContractMemory.machine a memory target contract machine
  have actualMachine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a target.machine.mem target :=
    ⟨(by intro region member address inside; rfl),machine.2⟩
  have pools := HeapEntry.related a base target.machine.mem target actualContract actualMachine entry space
  have ordinary := MachineMemory.ordinary_entry a base memory target contract machine entry space
  have frameBase : target.machine.x 6 = a.frames := machine.2.2.2.2.2.2.2.2
  have initialized : target.initialized = entryInitialized lexerS3 a := machine.2.1
  have targetPC := entry.pc
  change target.machine.pc = a.imageBase+BitVec.ofNat 64 0 at targetPC
  have targetRegions : target.entry.regions = entryRegions lexerS3 a := by rw [entry.canonical]; rfl
  refine ⟨root_valid,InitialOrigins.reachable,?_,?_,frameBase,frameBase,rfl,?_,MachineMemory.visible_entry a base memory target contract machine entry space,
    ?_,rfl,targetRegions,?_,?_,pools.sourceNoWrap,pools.targetNoWrap,?_⟩
  · change BitVec.ofNat 64 base = BitVec.ofNat 64 base+BitVec.ofNat 64 (4*0)
    simp
  · rw [PositionFacts.root]
    exact targetPC
  · intro q _ _
    exact InitialValues.view a base memory target contract space q
  · intro offset bound
    let region := privateFrameRegion lexerS3 a
    have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by simp [region,SPromote.ShiftedRegions.fixedRegions]
    have nowrap := (contract.2.2.2.2.2.2.1 region (ReferenceContract.fixed_member a region member)).1
    have inside := RegionMemory.region_range region a.frames 25904 nowrap (Nat.le_refl _) (Nat.le_refl _) offset bound
    exact (ordinary _ ⟨region,member,inside⟩).2
  · apply InitialOrigins.holds
    rfl
  · apply InitialOrigins.holds
    rfl
  · intro i bound
    refine ⟨pools.poolBytes i bound,?_,?_⟩
    · have one := pools.sourceInit i bound
      simpa [initializedRange,Lexer.RootSplit.Init.state,ReferenceEntry.state,FragmentV1Machine.lift] using one
    · have one := pools.targetInit i bound
      rw [initialized]
      simpa [initializedRange,Lexer.RootSplit.Init.state,ReferenceEntry.state,FragmentV1Machine.lift] using one

#print axioms initial
end SClean.Boundary
