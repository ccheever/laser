import STune.Split.Safety.Origins
import STune.Split.Safety.Entry

/-! [inferred] The safety simulation carries only the control and data facts
needed to interpret future addresses. Every component refers to the actual
optional words of the frozen source-PC projection.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — state the local actual-execution invariant.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions

def InputValues (run : Run) (cursor : Cursor) (before : Replay.State)
    (source target : FragmentV1Machine.State) : Prop :=
  ∃ environment, Meaning cursor.demand.sourceLive (Replay.interpret before).source environment run.a.frames source.machine ∧
    Meaning cursor.demand.targetLive (Replay.interpret before).target environment run.a.frames target.machine ∧ Bases run.a environment

def sourceStep (cursor : Cursor) (source : FragmentV1Machine.State) := optionalExec (Local.sourceOption cursor.index) source

def targetStep (cursor : Cursor) (target : FragmentV1Machine.State) := optionalExec (Local.targetOption cursor.index) target

def OutputValues (run : Run) (cursor : Cursor) (after : Replay.State)
    (source target : FragmentV1Machine.State) : Prop :=
  ∃ environment, Meaning cursor.demand.sourceOut (Replay.interpret after).source environment run.a.frames (sourceStep cursor source).machine ∧
    Meaning cursor.demand.targetOut (Replay.interpret after).target environment run.a.frames (targetStep cursor target).machine ∧ Bases run.a environment

def PC (run : Run) (index : Nat) (target : FragmentV1Machine.State) : Prop :=
  target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point (SClean.Position.point index))

structure RowResult (run : Run) (cursor : Cursor) (after : Replay.State) (source target : FragmentV1Machine.State) : Prop where
  safe : OptionalSafe (Local.targetOption cursor.index) target
  values : OutputValues run cursor after source target
  heap : Heap run cursor.demand.memoryOut (sourceStep cursor source) (targetStep cursor target)
  origins : AfterOrigins run cursor (targetStep cursor target)
  pc : ∀ next : Nat × Nat, next ∈ cursor.row.successors → next.2 < 8985 →
    (sourceStep cursor source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2) →
    PC run next.2 (targetStep cursor target)

structure RawResult (run : Run) (cursor : Cursor) (values : Replay.Pair) (source target : FragmentV1Machine.State) : Prop where
  safe : OptionalSafe (Local.targetOption cursor.index) target
  values : ∃ environment, Meaning cursor.demand.sourceOut values.source environment run.a.frames (sourceStep cursor source).machine ∧
    Meaning cursor.demand.targetOut values.target environment run.a.frames (targetStep cursor target).machine ∧ Bases run.a environment
  heap : Heap run cursor.demand.memoryOut (sourceStep cursor source) (targetStep cursor target)
  origins : AfterOrigins run cursor (targetStep cursor target)
  pc : ∀ next : Nat × Nat, next ∈ cursor.row.successors → next.2 < 8985 →
    (sourceStep cursor source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point next.2) →
    PC run next.2 (targetStep cursor target)

theorem reify_result (run : Run) (cursor : Cursor) (values : Replay.Pair) (source target : FragmentV1Machine.State)
    (result : RawResult run cursor values source target) :
    RowResult run cursor (Replay.reify values) source target := by
  obtain ⟨environment,left,right,bases⟩ := result.values
  exact ⟨result.safe,⟨environment,meaning_reify _ _ _ _ _ left cursor.source_out_bounds,
    meaning_reify_target _ _ _ _ _ right cursor.target_out_bounds,bases⟩,result.heap,result.origins,result.pc⟩

structure Active (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State) : Prop where
  reached : Replay.prefixRun cursor.block cursor.offset = some before
  values : InputValues run cursor before source target
  heap : Heap run cursor.demand.memoryLive source target
  origins : Origins run cursor target
  pc : PC run cursor.index target
  stack : source.machine.sp = target.machine.sp

end STune.Split.Safety
