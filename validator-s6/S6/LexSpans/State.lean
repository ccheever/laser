import S6.LexSpans.Parameters
import S6.ScanLine.FieldsUpdate
import S6.ScanLine.EmitScope

/-!
[inferred] All root State assignments preserve the actual record order and the
field-based callee entry. These rules apply to the Scope returned by Target.write.
-- @ref LLP 0002.003.001#8-the-s6-pilot — establish actual emit_fields/scan entries after root writes.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {s : Scope}

def stateComponent (state : LexState) (field : String) : Nat :=
  match field with
  | "ntok" => state.ntok | "nref" => state.nref | "depth" => state.depth
  | "line" => state.line | "base" => state.base | "seen" => state.seen
  | "first" => state.first | "second" => state.second | _ => 0

theorem state_component_read (named : field ∈ stateNames) :
    getField (.record (stateFields state)) field = .ok (stateWriteValue field (stateComponent state field)) := by
  simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
  rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

theorem state_read (state : Joint.FieldEntry.state s current)
    (fieldRead : getField (.record (stateFields current)) field = .ok value) :
    (do getField (← machineRead s.context s.loans "s") field) = .ok value := by
  obtain ⟨actual,read,agree⟩ := state
  simp only [read,Bind.bind,Except.bind,agree,fieldRead]

theorem state_fields (state : Joint.FieldEntry.state s current) : FieldsAgree s.context current := by
  obtain ⟨actual,read,agree⟩ := state
  exact fields_of_lookup (context_read_of_machine_read read) agree

theorem state_put (state : Joint.FieldEntry.state s current) (named : field ∈ stateNames) :
    Joint.FieldEntry.state (putField s "s" field (stateWriteValue field n)) (stateWithField current field n) := by
  have read := state_read state (state_component_read named)
  have plain : (do getField (← s.context.read "s") field) = .ok (stateWriteValue field (stateComponent current field)) := by
    obtain ⟨actual,read,agree⟩ := state
    simp only [context_read_of_machine_read read,Bind.bind,Except.bind,agree,state_component_read named]
  exact state_of_field_write state named (field_write plain)

theorem state_set_path (state : Joint.FieldEntry.state s current) (named : field ∈ stateNames)
    (writable : (s.readonly.contains "s" || s.loans.contains "s") = false)
    (rhs : ExprPath fullLayouts fullProgram expr s (stateWriteValue field n) s) :
    ScanLine.Prefix fullLayouts fullProgram [.set (.field "s" field) expr] s .normal
      (putField s "s" field (stateWriteValue field n)) := by
  have plain := fields_read (state_fields state) field (stateWriteValue field (stateComponent current field)) (by
    simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
    rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [stateFields,stateWriteValue,stateComponent])
  exact ScanLine.Prefix.setField writable (state_read state (state_component_read named)) rhs plain ScanLine.Prefix.nil

theorem Parameters.state_put (params : Parameters a s) (state : Joint.FieldEntry.state s current)
    (named : field ∈ stateNames) : Parameters a (putField s "s" field value) := by
  have plain := fields_read (state_fields state) field (stateWriteValue field (stateComponent current field)) (by
    simp only [stateNames,List.mem_cons,List.not_mem_nil,or_false] at named
    rcases named with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [stateFields,stateWriteValue,stateComponent])
  exact params.local (field_effect plain) (by
    intro name member
    simp only [List.mem_singleton]
    intro same
    subst name
    simpa [parameterNames] using member)

theorem state_read_borrow (state : Joint.FieldEntry.state s current) :
    Joint.FieldEntry.state (readBorrow s region) current := by
  obtain ⟨actual,read,agree⟩ := state
  refine ⟨actual,?_,agree⟩
  simp only [readBorrow,machineRead,read_loans_free read,Bool.false_eq_true,↓reduceIte]
  exact read_reserve_record (context_read_of_machine_read read)

#print axioms state_put
#print axioms state_set_path
end S6.LexSpans
