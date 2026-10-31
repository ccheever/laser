import SDscan.Split.Line.Source
import SDscan.Split.Line.MemoryState

/-! [inferred] The line replacement keeps all data memory. The two initial
images may differ, so equality is carried on initially shared bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve real caller bytes rather than equating different instruction images.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def SharedByte (run : Run 3) (address : Addr) : Prop :=
  (Reference.state 3 run.a run.target).machine.mem address = run.target.machine.mem address

structure Heap (run : Run 3) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (Reference.state 3 run.a run.target).entry
  targetEntry : target.entry = run.target.entry
  stack : source.machine.sp = target.machine.sp
  ghosts : source.initialized = target.initialized
  bytes : BytesEqual (SharedByte run) source.machine.mem target.machine.mem

theorem initial_heap (run : Run 3) : Heap run (Reference.state 3 run.a run.target) run.target := by
  refine ⟨rfl,rfl,rfl,?_,fun _ shared => shared⟩
  change entryInitialized lexerS3 run.a = run.target.initialized
  exact run.machine.2.1.symm

theorem Heap.regions {run : Run 3} {source target : FragmentV1Machine.State}
    (heap : Heap run source target) : source.entry.regions = target.entry.regions := by
  rw [heap.sourceEntry,heap.targetEntry,run.entry.canonical]
  rfl

theorem Heap.input {run : Run 3} {source target : FragmentV1Machine.State}
    (heap : Heap run source target) : target.entry.input = run.a := by
  rw [heap.targetEntry,run.entry.canonical]
  rfl

theorem shared_fixed (run : Run 3) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a)
    (address : Addr) (inside : region.Contains address) : SharedByte run address :=
  Reference.preserve 3 run.a run.memory run.target run.contract run.entry region member address inside

theorem shared_source (run : Run 3) (i : Nat) (inside : i < run.a.n+64) :
    SharedByte run (run.a.source+BitVec.ofNat 64 i) := by
  let region := Contract.sourceRegion run.a
  exact shared_fixed run region List.mem_cons_self _
    (Hoare.CoreRules.region_offset_contains region (Contract.source_noWrap run.a run.memory run.contract) i inside)

theorem shared_frame (run : Run 3) (i : Nat) (inside : i < 25904) :
    SharedByte run (run.a.frames+BitVec.ofNat 64 i) := by
  let region := privateFrameRegion lexerS3 run.a
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a := by
    simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false]
    exact Or.inr (Or.inr (Or.inr (Or.inr (Or.inr rfl))))
  exact shared_fixed run region member _
    (Hoare.CoreRules.region_offset_contains region run.entry.frameNoWrap i inside)

theorem Heap.source_bytes {run : Run 3} {source target : FragmentV1Machine.State}
    (heap : Heap run source target) (i : Nat) (inside : i < run.a.n+64) :
    ScanSpec.byteAt source.machine.mem run.a.source i = ScanSpec.byteAt target.machine.mem run.a.source i :=
  heap.bytes _ (shared_source run i inside)

theorem Heap.descriptor_equal {run : Run 3} {source target : FragmentV1Machine.State}
    (heap : Heap run source target) (sourceBase : source.machine.x 6 = run.a.frames)
    (targetBase : target.machine.x 6 = run.a.frames) : SDscan.Split.Line.descriptor source.machine = SDscan.Split.Line.descriptor target.machine := by
  unfold SDscan.Split.Line.descriptor
  rw [sourceBase,targetBase]
  apply read_equal
  intro i bound
  have shared := shared_frame run (19616+i) (by omega)
  have address : run.a.frames+19616+BitVec.ofNat 64 i = run.a.frames+BitVec.ofNat 64 (19616+i) := by
    rw [BitVec.ofNat_add,BitVec.add_assoc]
    bv_omega
  rw [address]
  exact heap.bytes _ shared

#print axioms initial_heap
#print axioms Heap.descriptor_equal
end SDscan.Split.Line
