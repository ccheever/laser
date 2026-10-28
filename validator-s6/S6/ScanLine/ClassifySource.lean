import S6.ScanLine.EmitCall

/-!
[inferred] First/second classification and the seen charge use the generic
field-write rules at the machine's actual record order.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared post-dispatch classification.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {s : Scope} {state : LexState}

def firstSource : List Surface.Stmt := [.branch (.binary .eq (.field "s" "seen") (.num .size 0))
  [.set (.field "s" "first") (.var "kind")] []]
def secondSource : List Surface.Stmt := [.branch (.binary .eq (.field "s" "seen") (.num .size 1))
  [.set (.field "s" "second") (.var "kind")] []]
def firstState (state : LexState) (kind : Nat) : LexState :=
  {state with first := if state.seen=0 then kind else state.first}
def secondState (state : LexState) (kind : Nat) : LexState :=
  {state with second := if state.seen=1 then kind else state.second}
def firstScope (s : Scope) (state : LexState) (kind : Nat) : Scope :=
  if state.seen=0 then putField s "s" "first" (Val.nat .u32 kind) else s
def secondScope (s : Scope) (state : LexState) (kind : Nat) : Scope :=
  if state.seen=1 then putField s "s" "second" (Val.nat .u32 kind) else s

theorem first_source (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (readKind : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 kind)) (small : state.seen < 2^64) :
    Prefix fullLayouts fullProgram firstSource s .normal (firstScope s state kind) := by
  have seen := field_machine_read (Bool.or_eq_false_iff.mp header.caller.state).2
    (fields "seen" (Val.nat .size state.seen) (by simp [stateFields]))
  apply Prefix.branch (nat_eq (ExprPath.field seen) (ExprPath.num (k := .size) (n := 0) (by decide)) small (by decide))
  by_cases zero : state.seen=0
  · simp only [zero,beq_self_eq_true,ite_true,List.append_nil,firstScope]
    have old := fields "first" (Val.nat .u32 state.first) (by simp [stateFields])
    exact Prefix.setField header.caller.state (field_machine_read (Bool.or_eq_false_iff.mp header.caller.state).2 old)
      (ExprPath.var readKind) old Prefix.nil
  · simp only [show (state.seen == 0) = false from by simp [zero],Bool.false_eq_true,ite_false,List.append_nil,firstScope,zero]
    exact Prefix.nil

theorem second_source (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (readKind : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 kind)) (small : state.seen < 2^64) :
    Prefix fullLayouts fullProgram secondSource s .normal (secondScope s state kind) := by
  have seen := field_machine_read (Bool.or_eq_false_iff.mp header.caller.state).2
    (fields "seen" (Val.nat .size state.seen) (by simp [stateFields]))
  apply Prefix.branch (nat_eq (ExprPath.field seen) (ExprPath.num (k := .size) (n := 1) (by decide)) small (by decide))
  by_cases one : state.seen=1
  · simp only [one,beq_self_eq_true,ite_true,List.append_nil,secondScope]
    have old := fields "second" (Val.nat .u32 state.second) (by simp [stateFields])
    exact Prefix.setField header.caller.state (field_machine_read (Bool.or_eq_false_iff.mp header.caller.state).2 old)
      (ExprPath.var readKind) old Prefix.nil
  · simp only [show (state.seen == 1) = false from by simp [one],Bool.false_eq_true,ite_false,List.append_nil,secondScope,one]
    exact Prefix.nil

theorem first_fields (fields : FieldsAgree s.context state) : FieldsAgree (firstScope s state kind).context (firstState state kind) := by
  by_cases zero : state.seen=0
  · simpa only [firstScope,firstState,zero,ite_true,putField] using fields_first (first := kind) fields
  · simpa only [firstScope,firstState,zero,ite_false] using fields

theorem second_fields (fields : FieldsAgree s.context state) : FieldsAgree (secondScope s state kind).context (secondState state kind) := by
  by_cases one : state.seen=1
  · simpa only [secondScope,secondState,one,ite_true,putField] using fields_second (second := kind) fields
  · simpa only [secondScope,secondState,one,ite_false] using fields

theorem first_header (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state) :
    CursorScope a (firstScope s state kind) cursor finish := by
  by_cases zero : state.seen=0
  · simpa only [firstScope,zero,ite_true] using header.put_field (value := Val.nat .u32 kind)
      (fields "first" (Val.nat .u32 state.first) (by simp [stateFields])) (by decide) (by decide) (by decide)
  · simpa only [firstScope,zero,ite_false] using header

theorem second_header (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state) :
    CursorScope a (secondScope s state kind) cursor finish := by
  by_cases one : state.seen=1
  · simpa only [secondScope,one,ite_true] using header.put_field (value := Val.nat .u32 kind)
      (fields "second" (Val.nat .u32 state.second) (by simp [stateFields])) (by decide) (by decide) (by decide)
  · simpa only [secondScope,one,ite_false] using header

theorem first_effect (fields : FieldsAgree s.context state) : LocalEffect ["s"] s (firstScope s state kind) := by
  by_cases zero : state.seen=0
  · simpa only [firstScope,zero,ite_true] using field_effect (value := Val.nat .u32 kind)
      (fields "first" (Val.nat .u32 state.first) (by simp [stateFields]))
  · simpa only [firstScope,zero,ite_false] using (LocalEffect.refl (writes := ["s"]) (s := s))

theorem second_effect (fields : FieldsAgree s.context state) : LocalEffect ["s"] s (secondScope s state kind) := by
  by_cases one : state.seen=1
  · simpa only [secondScope,one,ite_true] using field_effect (value := Val.nat .u32 kind)
      (fields "second" (Val.nat .u32 state.second) (by simp [stateFields]))
  · simpa only [secondScope,one,ite_false] using (LocalEffect.refl (writes := ["s"]) (s := s))

def classifyFinal (s : Scope) (state : LexState) (kind : Nat) : Scope :=
  putField (secondScope (firstScope s state kind) (firstState state kind) kind) "s" "seen" (Val.nat .size (state.seen+1))

theorem commit_source_shape : commit = firstSource ++ secondSource ++
    [.addAssign (.field "s" "seen") (.num .size 1),.invoke "emit" emitArgs] := rfl

theorem classification_source (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (readKind : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 kind)) (bound : state.seen+1 ≤ IntTy.size.max) :
    Prefix fullLayouts fullProgram (commit.take 3) s .normal (classifyFinal s state kind) ∧
    FieldsAgree (classifyFinal s state kind).context (ScanSplit.Commit.preEmit state kind state.depth) ∧
    CursorScope a (classifyFinal s state kind) cursor finish ∧ LocalEffect ["s"] s (classifyFinal s state kind) := by
  let first := firstScope s state kind
  let second := secondScope first (firstState state kind) kind
  have firstFields := first_fields (kind := kind) fields
  have firstHeader := first_header (kind := kind) header fields
  have firstEffect := first_effect (kind := kind) fields
  have secondFields := second_fields (kind := kind) firstFields
  have secondHeader := second_header (kind := kind) firstHeader firstFields
  have secondEffect := second_effect (kind := kind) firstFields
  have read := secondFields "seen" (Val.nat .size state.seen) (by simp [stateFields,firstState,secondState])
  have wholeEffect := firstEffect.trans (secondEffect.trans (field_effect (value := Val.nat .size (state.seen+1)) read))
  have source : Prefix fullLayouts fullProgram (firstSource ++ secondSource ++ [.addAssign (.field "s" "seen") (.num .size 1)])
      s .normal (classifyFinal s state kind) := by
    apply Prefix.append (Prefix.append (first_source header fields readKind (by change state.seen+1 ≤ 9007199254740991 at bound; omega))
      (second_source firstHeader firstFields ((firstEffect.machineRead (by simp : "kind" ∉ ["s"])).trans readKind)
        (by change state.seen+1 ≤ 9007199254740991 at bound; change state.seen < 2^64; omega)))
    apply Prefix.addField (value := Val.nat .size (state.seen+1)) secondHeader.caller.state
      (field_machine_read (Bool.or_eq_false_iff.mp secondHeader.caller.state).2 read) read (ExprPath.num (by decide))
    · exact (size_add_range state.seen 1 (by change state.seen+1 ≤ 9007199254740991 at bound; omega) (by decide)).trans (by simp [bound])
    · exact Prefix.nil
  refine ⟨?_,?_,?_,wholeEffect⟩
  · exact source
  · simpa only [classifyFinal,putField,ScanSplit.Commit.preEmit,ScanSplit.Commit.classified,firstState,secondState] using fields_seen (seen := state.seen+1) secondFields
  · exact secondHeader.put_field (value := Val.nat .size (state.seen+1)) read (by decide) (by decide) (by decide)

#print axioms classification_source
end S6.ScanLine
