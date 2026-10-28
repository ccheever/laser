import S6.Root.ResultShape.Machine

/-!
[inferred] Preserve the actual returned source values and declaration order.
The observation reads their named fields and the final source memory/init map.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the same checked visible projection on both sides.
-/
namespace S6.Root
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Runtime field values, retained exactly as the source machine returns them. -/
structure LexOut where
  ntok : Val
  nref : Val
  consumed : Val

def LexOut.value (out : LexOut) : Val :=
  .record [("ntok",out.ntok),("nref",out.nref),("consumed",out.consumed)]

def SourceRun (a : EntryInput) (m : Mem) (out : LexOut) (final : Scope) : Prop :=
  Exec fullLayouts fullProgram (sourceStart a m)
    (final.machine (.flow (.returned out.value)) [])

def sourceObservation (a : EntryInput) (final : Scope) (out : LexOut) : Option Observation := do
  let ntok ← out.ntok.asNat.toOption
  let nref ← out.nref.asNat.toOption
  let consumed ← out.consumed.asNat.toOption
  observeChecked a final.context.heap.mem final.context.heap.initialized ntok nref consumed

theorem lex_spans_return_shape :
    ResultShape.BodyShape (.record ["ntok","nref","consumed"]) lexSpans.body := by
  simp only [lexSpans,ResultShape.BodyShape,ResultShape.StmtShape]
  repeat' constructor
  exact ResultShape.ExprShape.record
    (fields := [("ntok",_,false),("nref",_,false),("consumed",_,true)])

/-- This derives the record's names from the actual source path, rather than
assigning names to the flattened IR return list. -/
theorem lexOut_of_path
    (path : BodyPath fullLayouts fullProgram lexSpans.body entry (.returned result) final) :
    ∃ out : LexOut, result = out.value := by
  have shape := ResultShape.body_path lex_spans_return_shape path
  cases result <;> simp only [ResultShape.Tag.holds] at shape
  all_goals try contradiction
  rename_i fields
  cases fields with
  | nil => simp at shape
  | cons first rest =>
    cases rest with
    | nil => simp at shape
    | cons second rest =>
      cases rest with
      | nil => simp at shape
      | cons third rest =>
        cases rest with
        | cons fourth rest => simp at shape
        | nil =>
          rcases first with ⟨first,x⟩
          rcases second with ⟨second,y⟩
          rcases third with ⟨third,z⟩
          simp only [List.map_cons,List.map_nil,List.cons.injEq,and_true] at shape
          obtain ⟨rfl,rfl,rfl⟩ := shape
          exact ⟨⟨x,y,z⟩,rfl⟩

theorem source_run_of_body
    (path : BodyPath fullLayouts fullProgram lexSpans.body (sourceEntry a m)
      (.returned out.value) final) : SourceRun a m out final := path.exec

theorem source_run_executable (run : SourceRun a m out final) :
    ∃ fuel, runMachine fullLayouts fullProgram fuel (sourceStart a m) =
      .ok (final.machine (.flow (.returned out.value)) []) := exec_complete run

/-- A source failure cannot coexist with the completed source root. This uses
determinism of the permission-carrying machine, including all continuations. -/
theorem source_run_no_failure (run : SourceRun a m out final) (trapped : Scope) (error : Error)
    (failed : Exec fullLayouts fullProgram (sourceStart a m)
      (trapped.machine (.failed error) [])) : False := by
  have same := exec_deterministic run failed
  have control := congrArg Machine.control same
  cases control

end S6.Root
