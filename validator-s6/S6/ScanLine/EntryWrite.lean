import S6.ScanLine.State
import S6.Helpers.EmitFields

/-!
[observed] Source field writes retain the actual move-to-front record order.
[inferred] Named State correspondence is closed under each such write, starting
with the fresh literal in lex_spans. No source Scope is reordered.
-- @ref LLP 0002.003.001#8-the-s6-pilot — non-vacuous State entries at actual calls.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

/-- Update precisely the selected State component; other names leave it alone. -/
def stateWithField (s : LexState) (field : String) (n : Nat) : LexState :=
  match field with
  | "ntok" => {s with ntok := n}
  | "nref" => {s with nref := n}
  | "depth" => {s with depth := n}
  | "line" => {s with line := n}
  | "base" => {s with base := n}
  | "seen" => {s with seen := n}
  | "first" => {s with first := n}
  | "second" => {s with second := n}
  | _ => s

/-- The source value constructor used for that component by stateFields. -/
def stateWriteValue (field : String) (n : Nat) : Val :=
  match field with
  | "line" | "first" | "second" => Val.nat .u32 n
  | _ => Val.nat .size n

theorem state_write_value (named : field ∈ stateNames) :
    getField (.record (stateFields (stateWithField s field n))) field =
      .ok (stateWriteValue field n) := by
  simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
  rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

theorem state_write_other (named : field ∈ stateNames) (different : name ≠ field) :
    getField (.record (stateFields s)) name =
      getField (.record (stateFields (stateWithField s field n))) name := by
  simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
  rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals
    simp only [stateWithField,getField,stateFields,List.find?,
      beq_eq_false_iff_ne.mpr (Ne.symm different)]

/-- The output context is exactly Target.write's result on the input context.
The Scope retains its loans and readonly roots; no record normalization occurs. -/
theorem state_field_write (entry : Scope) (s : LexState) (field : String) (n : Nat)
    (state : Joint.FieldEntry.state entry s) (named : field ∈ stateNames) :
    ∃ context,
      (Target.field "s" field).write entry.context (stateWriteValue field n) = .ok context ∧
      Joint.FieldEntry.state {entry with context} (stateWithField s field n) := by
  obtain ⟨actual,read,agree⟩ := state
  let context := entry.context.set "s" (.record (updatedFields actual field (stateWriteValue field n)))
  refine ⟨context,?_,updatedFields actual field (stateWriteValue field n),?_,?_⟩
  · simp only [Target.write,context_read_of_machine_read read,context,updatedFields,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp only [machineRead,Joint.FieldEntry.state_no_loan read,Bool.false_eq_true,
      ↓reduceIte,context,Joint.FieldEntry.read_set_record]
  · intro name
    by_cases same : name = field
    · subst name
      exact field_get_updated_same.trans (state_write_value named).symm
    · exact (field_get_updated_other same).trans ((agree name).trans (state_write_other named same))

/-- Apply preservation to any observed successful write, without choosing or
changing its output context. -/
theorem state_of_field_write (state : Joint.FieldEntry.state entry s)
    (named : field ∈ stateNames)
    (write : (Target.field "s" field).write entry.context (stateWriteValue field n) = .ok context) :
    Joint.FieldEntry.state {entry with context} (stateWithField s field n) := by
  obtain ⟨actual,written,after_⟩ := state_field_write entry s field n state named
  have same := Except.ok.inj (written.symm.trans write)
  exact same ▸ after_

def freshState : LexState := ⟨0,0,0,0,0,0,0,0⟩

def stateLiteral : Surface.Expr := .record "State" [
  ("ntok",.num .size 0,false),("nref",.num .size 0,false),
  ("depth",.num .size 0,false),("line",.num .u32 0,false),
  ("base",.num .size 0,false),("seen",.num .size 0,false),
  ("first",.num .u32 0,false),("second",.num .u32 0,false)]

/-- This is the literal in the independently source-checked lex_spans term. -/
theorem lex_spans_state_literal : lexSpans.body[5]? = some (.letMut "s" stateLiteral) := rfl

theorem state_literal_path (entry : Scope) :
    ExprPath fullLayouts fullProgram stateLiteral entry (.record (stateFields freshState)) entry := by
  intro stack
  iterate 17 apply MachineSteps.next rfl
  exact .refl

/-- Fresh mutable binding, with arbitrary heap, reservations and unrelated loans.
The introduced name must be available, as at lex_spans function entry. -/
theorem state_literal_entry (entry : Scope) (available : entry.loans.contains "s" = false) :
    Joint.FieldEntry.state
      {entry with
        context := entry.context.set "s" (.record (stateFields freshState)),
        readonly := entry.readonly.filter (· != "s")} freshState := by
  refine ⟨stateFields freshState,?_,fun _ => rfl⟩
  simp only [machineRead,available,Bool.false_eq_true,↓reduceIte,Joint.FieldEntry.read_set_record]

theorem state_literal_binding (entry : Scope) :
    BodyPath fullLayouts fullProgram [.letMut "s" stateLiteral] entry .normal
      {entry with
        context := entry.context.set "s" (.record (stateFields freshState)),
        readonly := entry.readonly.filter (· != "s")} :=
  BodyPath.letMut (state_literal_path entry) BodyPath.nil

end S6.ScanLine
