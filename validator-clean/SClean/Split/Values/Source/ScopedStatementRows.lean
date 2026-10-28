/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedStatementRows.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedFallthrough
import SClean.Split.Values.Source.ScopedStructural
import SClean.Split.Values.Source.ScopedJumps
import SClean.Split.Values.Source.ScopedDataAssignment
import SClean.Split.Values.Source.ScopedDataLoad
import SClean.Split.Values.Source.ScopedDataStore
import SClean.Split.Values.Source.ScopedTestBranch
import SClean.Split.Values.Source.ScopedTestLoopBody
import SClean.Split.Values.Source.ScopedLoopLoopCases
import S4Homes.Recipe.LaneFree

/-!
[inferred] All ordinary statement rows retain public scope on the actual
inline image. Caller placement and reachable buffer provenance discharge the
data footprint; no statement scope is assumed from machine DataSafe.
-- @ref LLP 0002.003#118-s4-the-route — close the public-scope statement families before frame-transfer composition.
-/
namespace SClean.Split.Values.Source.ScopedStatementRows
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open S4Homes
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_static : Recipe.Static atomicWide SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage :=
  Recipe.static_of_compile atomicWide _ _ _ SInline.recipe_compiles

theorem small_frame : SInline.inlineProgram.entry.frameBytes ≤ 32768 := by
  rw [SInline.entry_eq,FrameRuntime.extent]
  omega

theorem small_image : 4*SInline.inlineRecipeImage.intentions.length < 2^64 := by
  rw [SourcePlacement.instruction_count]
  omega

def CaseSteps (select : Config → Prop) : Prop :=
  ∀ (caller : PublicLowering.Caller) ir next source, BufferProvenance.ConfigRegions (· ≠ "$image") ir → ConfigNames ir →
    PublicLowering.Related caller ir source → ¬ R3.FrameTransfer ir → select ir →
    Showcase.FragmentV1.step SInline.inlineProgram ir = .next next →
    SafeTransition SInline.inlineProgram caller.sourceInput ir.state next.state →
    ∃ target, PublicLowering.Segment caller source target ∧ PublicLowering.Related caller next target

theorem data : CaseSteps (R3.AtStatement R3.DataStatement) := by
  intro caller ir next source regions names related _ selected stepped safe
  have expressions := ScopedExpressions.inline_correct caller.input.frames caller.input.imageBase
  have footprint := PublicData.caller caller ir regions
  obtain ⟨statement,rest,selected,todo⟩ := selected
  cases selected with
  | assign destination value =>
    exact ScopedData.assign_step _ _ source_static home_laws expressions small_frame small_image related destination value rest todo stepped
  | load destination buffer index field check =>
    exact ScopedData.load_step _ _ source_static home_laws expressions small_frame small_image related footprint (pool_facts caller ir names) destination buffer index field check rest todo stepped safe
  | store buffer index field value check =>
    exact ScopedData.store_step _ _ source_static home_laws expressions small_frame small_image related footprint buffer index field value check rest todo stepped safe

theorem fallthrough : CaseSteps (R3.AtStatement R3.AtomicErased) := by
  intro caller ir next source _ _ related _ selected stepped _
  exact ScopedFallthrough.fallthrough _ _ _ source_static home_laws caller.sourceInput ir next source related selected stepped
    caller.input.frames caller.input.imageBase

theorem structural : CaseSteps R3.StructuralCase := by
  intro caller ir next source _ _ related _ selected stepped _
  exact ScopedStructural.structural_steps _ _ _ source_static home_laws caller.sourceInput ir next source related selected stepped
    caller.input.frames caller.input.imageBase

theorem jumps : CaseSteps (R3.AtStatement R3.JumpStatement) := by
  intro caller ir next source _ _ related _ selected stepped _
  exact ScopedJumps.jumps _ _ _ source_static caller.sourceInput ir next source related selected stepped
    caller.input.frames caller.input.imageBase

theorem tests : CaseSteps R3.TestCase := by
  intro caller ir next source _ _ related _ test sourceStep _
  have expressions := ScopedExpressions.inline_correct caller.input.frames caller.input.imageBase
  cases test with
  | branch condition yes no rest todo =>
    have same : {ir with todo := .branch condition yes no::rest} = ir := by simp only [←todo]
    obtain ⟨value,evaluated,target⟩ := Simulation.Statements.branch_source
      SInline.inlineProgram ir next rest condition yes no (by simpa only [same] using sourceStep)
    rw [target]
    exact ScopedTests.branch_entry _ _ source_static expressions related condition yes no rest todo value evaluated
  | loopTrue prep condition ann body previous rest todo evaluated =>
    have same : {ir with todo := .loopTest prep condition ann body previous::rest} = ir := by simp only [←todo]
    rcases Simulation.Statements.loop_test_source SInline.inlineProgram ir next rest prep body condition ann previous
        (by simpa only [same] using sourceStep) with falseCase | trueCase
    · have impossible := falseCase.1.symm.trans evaluated
      cases impossible
    · obtain ⟨_,rank,target⟩ := trueCase
      rw [target]
      exact ScopedTests.loop_body_entry _ _ source_static expressions related prep body condition ann previous rank rest todo evaluated

theorem loop_exit : CaseSteps R3.LoopExitCase := by
  intro caller ir next source _ _ related _ selected stepped _
  cases selected with
  | falseTest prep condition ann body previous rest todo evaluated =>
    exact ScopedLoop.false_test_step _ _ source_static
      (ScopedExpressions.inline_correct caller.input.frames caller.input.imageBase) related prep body condition ann previous rest todo evaluated stepped
  | breakDone ann rest todo =>
    exact ScopedLoop.break_done_step _ _ source_static related ann rest todo stepped

theorem unsupported : CaseSteps (R3.AtStatement R3.LaneStatement) := by
  intro _ _ _ _ _ _ related _ selected _ _
  obtain ⟨statement,rest,lane,todo⟩ := selected
  exact False.elim (Recipe.lane_statement_impossible source_static related lane rest todo)

#print axioms data
#print axioms tests
#print axioms loop_exit
end SClean.Split.Values.Source.ScopedStatementRows
