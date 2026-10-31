import SDscan.Split.HelperIdent.AtCallFacts
import SDscan.Split.HelperIdent.HomeResources

/-! [inferred] Expand a collapsed byte-at row into its actual BL and callee
path. All source entry resources are recovered from that actual safe prefix;
its matching target path is constructed and proved safe.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain one actual call execution for every completion clause.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def atCalled (index : Nat) (s : FragmentV1Machine.State) : FragmentV1Machine.State := Word.exec (Typing.instruction index) s
def atCallCode (index : Nat) (s : FragmentV1Machine.State) : List Instr :=
  [Typing.instruction index]++atPath (atInside (atCalled index s).machine)

structure AtCallExecution (run : Run 0) (index : Nat) (code : List Instr) (source target : FragmentV1Machine.State) (rest : List Instr) : Prop where
  split : code = atCallCode index source++rest
  sourceTail : Tail run rest (Word.execute (atCallCode index source) source)
  sourceLocated : Word.Located SShape.shapedImage (atCallCode index source) source
  targetLocated : Word.Located localImage (atCallCode index target) target
  targetSafe : Word.Safe (atCallCode index target) target
  pair : AtPairResult run (atCalled index source) (atCalled index target)

theorem at_call_execution (run : Run 0) (index : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (code : List Instr) (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (tail : Tail run code source) (notGate : gate index = false) (called : atCall index = true) :
    ∃ rest, AtCallExecution run index code source target rest := by
  obtain ⟨off,literal,point⟩ := at_shape index called
  have typed := tail_current run index bound code source target pair tail
  have offset := call_offset run index source typed off literal
  rw [point] at offset
  let left := atCalled index source
  let right := atCalled index target
  have leftBase : left.machine.x 6 = run.a.frames := by
    change (Arm64.exec (Typing.instruction index) source.machine).x 6 = _
    rw [literal,call_register source.machine off 6 (by decide)]
    exact pair.sourceBase
  have rightBase : right.machine.x 6 = run.a.frames := by
    change (Arm64.exec (Typing.instruction index) target.machine).x 6 = _
    rw [literal,call_register target.machine off 6 (by decide)]
    exact pair.targetBase
  have leftPC : left.machine.pc = left.entry.input.imageBase+(5068#64) := by
    change (Arm64.exec (Typing.instruction index) source.machine).pc = source.entry.input.imageBase+(5068#64)
    rw [source_input run index source target pair,literal]
    exact call_to run.a.imageBase index 1267 off offset source.machine pair.sourcePC
  have rightPC : right.machine.pc = right.entry.input.imageBase+(5068#64) := by
    change (Arm64.exec (Typing.instruction index) target.machine).pc = target.entry.input.imageBase+(5068#64)
    rw [target_input run index source target pair,literal]
    exact call_to run.a.imageBase index 1267 off offset target.machine pair.targetPC
  have callSourceLocated : Word.Located SShape.shapedImage [Typing.instruction index] source := by
    refine ⟨⟨index,by rw [SShape.DecodeFacts.instruction_count]; exact bound,SShape.Lookup.target index bound,?_⟩,trivial⟩
    rw [source_input run index source target pair]
    exact pair.sourcePC
  have calleeSourceLocated := at_located SShape.shapedImage at_in_source SShape.DecodeFacts.instruction_count left
    (by rw [leftBase]; exact run.entry.frameNoWrap) leftPC
  have sourceLocated : Word.Located SShape.shapedImage (atCallCode index source) source :=
    (Word.located_append _ _ _ _).mpr ⟨callSourceLocated,calleeSourceLocated⟩
  obtain ⟨rest,split,next,safePrefix⟩ := Tail.consume run code (atCallCode index source) source tail sourceLocated
  have calleeSafe : Word.Safe (atPath (atInside left.machine)) left :=
    ((Word.safe_append [Typing.instruction index] _ source).mp safePrefix).2
  have regionLeft : Recipe.frameRegion lexerS3 run.a ∈ left.entry.regions := by
    change Recipe.frameRegion lexerS3 run.a ∈ source.entry.regions
    rw [pair.sourceEntry]
    exact privateFrameRegion_mem lexerS3 run.a
  have regionRight : Recipe.frameRegion lexerS3 run.a ∈ right.entry.regions := by
    change Recipe.frameRegion lexerS3 run.a ∈ target.entry.regions
    rw [pair.targetEntry,run.entry.canonical]
    exact privateFrameRegion_mem lexerS3 run.a
  have availableLeft : SourceAvailable run.a left := available_after run.a source tail.context.available [Typing.instruction index]
  have homes : Typing.Homes (Typing.environment run) left := by
    change Typing.Homes _ (Word.exec (Typing.instruction index) source)
    rw [literal]
    exact call_homes _ source off typed.homes
  have sourceResources := at_source_resources run left leftBase regionLeft availableLeft homes leftPC calleeSafe
  have memory : SPromote.MemoryFrame.EqualOn (Common run.a) left right := by
    change SPromote.MemoryFrame.EqualOn _ (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target)
    rw [literal]
    exact call_memory_pair run.a source target off pair.memory
  have sameRegions : left.entry.regions = right.entry.regions := regions run index source target pair
  have availableRight := available_pair run left right sameRegions availableLeft memory
  have cells (offset : Nat) (member : offset ∈ [2224,2272,2280]) : CellPair run.a offset left right := by
    have old := pair.homes offset (at_home_input index (facts index bound reached) notGate called offset member)
    change CellPair run.a offset (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target)
    rw [literal]
    exact call_cell_pair run.a offset source target off old
  have targetResources := at_target_resources run left right sourceResources rightBase regionRight availableRight
    (cells 2224 (by simp)) (cells 2272 (by simp)) (cells 2280 (by simp))
  have result := at_pair run left right sourceResources targetResources.1 targetResources.2 memory leftPC rightPC
  refine ⟨rest,split,next,sourceLocated,?_,?_,result⟩
  · exact (Word.located_append _ _ _ _).mpr ⟨ordinary_located run index bound reached source target pair,result.targetLocated⟩
  · refine (Word.safe_append _ _ _).mpr ⟨?_,result.targetSafe⟩
    rw [literal]
    exact noAccess_safe _ rfl _

#print axioms at_call_execution
end SDscan.Split.HelperIdent.Contextual
