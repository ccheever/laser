import STune.Split.Safety.Access
import SClean.Split.Control.PoolTail
import SClean.PrivateFrame

/-! [inferred] Scalar data memory excludes compacted code and saved links.
The pool tail has identical coordinates and bytes, while private data words
are retained only while demanded by a subsequent real read.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — track the bytes and ghosts required by actual accesses.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def PoolByte (a : EntryInput) (address : Addr) : Prop :=
  ∃ byte, byte < 312 ∧ address = a.imageBase+BitVec.ofNat 64 (24108+byte)

def PrivateByte (a : EntryInput) (live : List Nat) (address : Addr) : Prop :=
  ∃ offset ∈ live, ∃ byte, byte < 8 ∧ address = a.frames+BitVec.ofNat 64 (offset+byte)

def DataByte (a : EntryInput) (live : List Nat) (address : Addr) : Prop :=
  SClean.MachineMemory.Visible a address ∨ PoolByte a address ∨ PrivateByte a live address

structure Heap (run : Run) (live : List Nat) (source target : FragmentV1Machine.State) : Prop where
  regions : source.entry.regions = target.entry.regions
  targetRegions : target.entry.regions = entryRegions lexerS3 run.a
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  bytes : ∀ address, DataByte run.a live address → source.machine.mem address = target.machine.mem address
  ghosts : ∀ address, source.initialized address = target.initialized address

set_option maxHeartbeats 0 in
theorem pool_tail : SClean.cleanImage.words.drop 6027 = tunedImage.words.drop 6027 := by decide +kernel

theorem placed_pool_tail (base : Addr) (source target : Mem)
    (left : Placed SClean.cleanImage.words base source) (right : Placed tunedImage.words base target) :
    ∀ byte, byte < 312 → source (base+BitVec.ofNat 64 (24108+byte)) = target (base+BitVec.ofNat 64 (24108+byte)) := by
  intro byte bound
  have word : byte/4 < 78 := by omega
  have byteBound : byte%4 < 4 := Nat.mod_lt _ (by decide)
  have leftBound : 6027+byte/4 < SClean.cleanImage.words.length := by rw [SClean.DecodeFacts.word_count]; omega
  have rightBound : 6027+byte/4 < tunedImage.words.length := by rw [DecodeFacts.word_count]; omega
  have equal := congrArg (fun words : List (BitVec 32) => words[byte/4]?) pool_tail
  simp only [List.getElem?_drop,List.getElem?_eq_getElem leftBound,List.getElem?_eq_getElem rightBound,
    Option.some.injEq] at equal
  have sourceByte := SClean.Split.Control.placed_byte _ base source left _ leftBound _ byteBound
  have targetByte := SClean.Split.Control.placed_byte _ base target right _ rightBound _ byteBound
  have coordinate : base+BitVec.ofNat 64 (4*(6027+byte/4))+BitVec.ofNat 64 (byte%4) =
      base+BitVec.ofNat 64 (24108+byte) := by
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    congr 1
    congr 1
    omega
  rw [coordinate,equal] at sourceByte
  rw [coordinate] at targetByte
  exact sourceByte.trans targetByte.symm

theorem heap_initial (run : Run) (live : List Nat)
    (bounded : ∀ offset ∈ live, offset+8 ≤ 25904) :
    Heap run live (Reference.state run.a run.target) run.target := by
  refine ⟨initial_regions run,(PathCompletion.snapshot run.a run.target run.entry).2.1,
    run.machine.2.2.2.2.2.2.2.2,run.machine.2.2.2.2.2.2.2.2,?_,initial_ghosts run⟩
  intro address member
  rcases member with visible | pool | hidden
  · obtain ⟨region,regionMember,_role,inside⟩ := visible
    exact Reference.preserve run.a run.memory run.target run.contract run.entry region regionMember address inside
  · obtain ⟨byte,bound,rfl⟩ := pool
    exact placed_pool_tail run.a.imageBase _ _ (Reference.artifact run.a run.target run.entry).placed run.entry.placed byte bound
  · obtain ⟨offset,member,byte,bound,rfl⟩ := hidden
    apply Reference.preserve run.a run.memory run.target run.contract run.entry (privateFrameRegion lexerS3 run.a)
      (by simp [SPromote.ShiftedRegions.fixedRegions])
    apply Hoare.CoreRules.region_offset_contains (privateFrameRegion lexerS3 run.a) run.entry.frameNoWrap
    change offset+byte < 25904
    have limit := bounded offset member
    omega

theorem heap_restrict (run : Run) (before after : List Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run before source target) (subset : ∀ offset ∈ after, offset ∈ before) :
    Heap run after source target := by
  refine {heap with bytes := ?_}
  intro address member
  apply heap.bytes address
  rcases member with visible | pool | ⟨offset,member,byte,bound,equal⟩
  · exact Or.inl visible
  · exact Or.inr (Or.inl pool)
  · exact Or.inr (Or.inr ⟨offset,subset offset member,byte,bound,equal⟩)

theorem heap_read (run : Run) (live : List Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run live source target) (address : Addr) (bytes : Nat)
    (footprint : ∀ byte, byte < bytes → DataByte run.a live (address+BitVec.ofNat 64 byte)) :
    source.machine.mem.readLE address bytes = target.machine.mem.readLE address bytes := by
  apply Lower.readLE_congr
  exact fun byte bound => heap.bytes _ (footprint byte bound)

theorem optional_entry (instruction : Option Instr) (state : FragmentV1Machine.State) :
    (optionalExec instruction state).entry = state.entry := by cases instruction <;> rfl

theorem optional_machine (instruction : Option Instr) (state : FragmentV1Machine.State) :
    (optionalExec instruction state).machine = SClean.JointInterpretation.optional instruction state.machine := by
  cases instruction <;> rfl

theorem optional_no_stores (instruction : Option Instr) (state : FragmentV1Machine.State)
    (empty : ∀ candidate ∈ instruction.toList, Arm64.Conformance.stores candidate state.machine = []) :
    (optionalExec instruction state).machine.mem = state.machine.mem ∧
      (optionalExec instruction state).initialized = state.initialized := by
  cases instruction with
  | none => exact ⟨rfl,rfl⟩
  | some instruction =>
    have frame := SPromote.MemoryFrame.no_stores (fun _ => True) instruction state (empty instruction (by simp))
    exact ⟨funext (fun address => (frame address trivial).1),funext (fun address => (frame address trivial).2)⟩

theorem heap_no_stores (run : Run) (before after : List Nat) (source target : FragmentV1Machine.State)
    (left right : Option Instr) (heap : Heap run before source target)
    (subset : ∀ offset ∈ after, offset ∈ before)
    (leftEmpty : ∀ candidate ∈ left.toList, Arm64.Conformance.stores candidate source.machine = [])
    (rightEmpty : ∀ candidate ∈ right.toList, Arm64.Conformance.stores candidate target.machine = [])
    (leftBase : (optionalExec left source).machine.x 6 = run.a.frames)
    (rightBase : (optionalExec right target).machine.x 6 = run.a.frames) :
    Heap run after (optionalExec left source) (optionalExec right target) := by
  have restricted := heap_restrict run before after source target heap subset
  have first := optional_no_stores left source leftEmpty
  have second := optional_no_stores right target rightEmpty
  refine ⟨?_,?_,leftBase,rightBase,?_,?_⟩
  · simpa only [optional_entry] using heap.regions
  · simpa only [optional_entry] using heap.targetRegions
  · intro address member
    rw [first.1,second.1]
    exact restricted.bytes address member
  · intro address
    rw [first.2,second.2]
    exact heap.ghosts address

end STune.Split.Safety
