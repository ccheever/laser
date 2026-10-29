import SClean.Split.Safety.CleanupRetainedLoad
import SClean.Split.Safety.CleanupStoreRow
import SClean.Split.Safety.CleanupSchedule
import SClean.Split.Safety.CleanupSequential
import SClean.Split.Safety.CleanupCall
import SClean.Split.Safety.CleanupReturn
import SClean.Split.Safety.CleanupPredicates
import SClean.Split.Safety.CleanupComparisons

/-!
[inferred] Local row result needed for the SafetyRow path induction. The
value and control fields are local access-support invariants, with no premise
or proof imported from another split-row lane.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — state the zero/one-step safety induction result.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def cleanupSourceStep (index : Nat) (source : FragmentV1Machine.State) := Word.exec (Position.source index) source
def cleanupTargetStep (index : Nat) (target : FragmentV1Machine.State) := execOptional (targetOption index) target

def CleanupValues (run : Run) (context : CleanupBlock) (offset : Nat) (state : Tables.State)
    (source target : FragmentV1Machine.State) : Prop :=
  ∃ environment, JointRows.Related (sourceDemand context offset).live (targetDemand context offset).live
    (Tables.interpret state) environment run.a.frames source.machine target.machine ∧
    PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108)

def CleanupOutputValues (run : Run) (context : CleanupBlock) (offset : Nat) (state : Tables.State)
    (source target : FragmentV1Machine.State) : Prop :=
  ∃ environment, JointRows.Related (sourceDemand context offset).out (targetDemand context offset).out
    (Tables.interpret state) environment run.a.frames source.machine target.machine ∧
    PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108)

structure CleanupRowResult (run : Run) (context : CleanupBlock) (offset : Nat) (after : Tables.State)
    (source target : FragmentV1Machine.State) : Prop where
  safe : OptionalSafe (targetOption (context.block.start+offset)) target
  values : CleanupOutputValues run context offset after
    (cleanupSourceStep (context.block.start+offset) source) (cleanupTargetStep (context.block.start+offset) target)
  heap : CleanupHeap run (cleanupSourceStep (context.block.start+offset) source) (cleanupTargetStep (context.block.start+offset) target)
  control : ∀ nextIndex, nextIndex < 8985 →
    (cleanupSourceStep (context.block.start+offset) source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) →
    ∃ nextContext, (nextContext,nextIndex) ∈ (sourceDemand context offset).successors ∧
      CleanupControl run nextContext nextIndex (cleanupSourceStep (context.block.start+offset) source) (cleanupTargetStep (context.block.start+offset) target)
  internal : offset+1 < context.block.source.size →
    (cleanupSourceStep (context.block.start+offset) source).machine.pc = source.machine.pc+4

end SClean.Split.Safety
