import S6.LexSpans.LineLocals
import S6.LexSpans.StateUpdate

/-!
[inferred] Common source boundary after bad_col has been bound. It contains
only current values and permissions, never source execution/completion facts.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual indentation/scan/recovery source locals.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure LineSource (a : EntryInput) (c : Config) (scope : Scope) (l : RootSplit.Line)
    (state : LexState) (count savedDepth code bad : Nat) : Prop where
  view : RootView a c scope state count
  line : LineLocals scope l.pos l.finish l.next l.tab (l.pos-state.base)
  savedCount : machineRead scope.context scope.loans "saved_count" = .ok (Val.nat .size l.header.count)
  savedDepthRead : machineRead scope.context scope.loans "saved_depth" = .ok (Val.nat .size savedDepth)
  refusal : machineRead scope.context scope.loans "refusal" = .ok (Val.nat .u32 code)
  badCol : machineRead scope.context scope.loans "bad_col" = .ok (Val.nat .u32 bad)
  writableRefusal : (scope.readonly.contains "refusal" || scope.loans.contains "refusal") = false
  writableBad : (scope.readonly.contains "bad_col" || scope.loans.contains "bad_col") = false

theorem LineSource.with_todo (source : LineSource a c scope l state count depth code bad) :
    LineSource a {c with todo := todo} scope l state count depth code bad :=
  ⟨source.view.with_todo,source.line,source.savedCount,source.savedDepthRead,source.refusal,source.badCol,
    source.writableRefusal,source.writableBad⟩

theorem LineSource.put_refusal (source : LineSource a c scope l state count depth code bad) :
    LineSource a c (put scope "refusal" (Val.nat .u32 nextCode)) l state count depth nextCode bad := by
  have changed : S6.ScanLine.LocalEffect ["refusal"] scope (put scope "refusal" (Val.nat .u32 nextCode)) :=
    S6.ScanLine.LocalEffect.put (by simp)
  have view := source.view.local changed (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  exact ⟨view,source.line.after (RootRest.local changed (by simp [rootWorkingNames])),
    (changed.machineRead (by decide)).trans source.savedCount,(changed.machineRead (by decide)).trans source.savedDepthRead,
    read_put_scalar (Bool.or_eq_false_iff.mp source.writableRefusal).2,
    (changed.machineRead (by decide)).trans source.badCol,source.writableRefusal,source.writableBad⟩

theorem LineSource.at_ir (source : LineSource a c scope l state count depth code bad)
    (current : RootSplit.Current a t state count) (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (heap : Joint.Entry.heap t scope) : LineSource a t scope l state count depth code bad :=
  ⟨source.view.at_ir current consumed heap,source.line,source.savedCount,source.savedDepthRead,source.refusal,source.badCol,
    source.writableRefusal,source.writableBad⟩

theorem LineSource.read (source : LineSource a c scope l state count depth code bad)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : Hoare.CoreRules.ReadEffect RootPhysical.keep c.frame c.state t.state) :
    LineSource a t scope l state count depth code bad :=
  ⟨source.view.read frame callers effect,source.line,source.savedCount,source.savedDepthRead,source.refusal,source.badCol,
    source.writableRefusal,source.writableBad⟩

def clearSeenScope (s : Scope) : Scope := putField s "s" "seen" (Val.nat .size 0)
def clearFirstScope (s : Scope) : Scope := putField (clearSeenScope s) "s" "first" (Val.nat .u32 0)
def clearScope (s : Scope) : Scope := putField (clearFirstScope s) "s" "second" (Val.nat .u32 0)
def clearSource : List Surface.Stmt :=
  [.set (.field "s" "seen") (.num .size 0),.set (.field "s" "first") (.num .u32 0),.set (.field "s" "second") (.num .u32 0)]

theorem clear_state (fields : Joint.FieldEntry.state scope state) :
    Joint.FieldEntry.state (clearScope scope) (RootSplit.IndentScan.reset state) :=
  state_put (state_put (state_put fields (field := "seen") (n := 0) (by decide))
    (field := "first") (n := 0) (by decide)) (field := "second") (n := 0) (by decide)

theorem clear_effect (fields : Joint.FieldEntry.state scope state) :
    S6.ScanLine.LocalEffect ["s"] scope (clearScope scope) := by
  have f1 := state_put fields (field := "seen") (n := 0) (by decide)
  have f2 := state_put f1 (field := "first") (n := 0) (by decide)
  have p0 := (state_fields fields) "seen" (Val.nat .size state.seen) (by simp [stateFields])
  have p1 := (state_fields f1) "first" (Val.nat .u32 state.first) (by simp [stateFields,stateWithField])
  have p2 := (state_fields f2) "second" (Val.nat .u32 state.second) (by simp [stateFields,stateWithField])
  exact (field_effect (value := Val.nat .size 0) p0).trans
    ((field_effect (value := Val.nat .u32 0) p1).trans (field_effect (value := Val.nat .u32 0) p2))

theorem clear_source_path (fields : Joint.FieldEntry.state scope state)
    (writable : (scope.readonly.contains "s" || scope.loans.contains "s") = false) :
    ScanLine.Prefix fullLayouts fullProgram clearSource scope .normal (clearScope scope) := by
  have f1 := state_put fields (field := "seen") (n := 0) (by decide)
  have f2 := state_put f1 (field := "first") (n := 0) (by decide)
  have first := state_set_path fields (field := "seen") (n := 0) (by decide) writable
    (ExprPath.num (k := .size) (n := 0) (by decide))
  have second := state_set_path f1 (field := "first") (n := 0) (by decide) writable
    (ExprPath.num (k := .u32) (n := 0) (by decide))
  have third := state_set_path f2 (field := "second") (n := 0) (by decide) writable
    (ExprPath.num (k := .u32) (n := 0) (by decide))
  exact first.append (second.append third)

theorem LineSource.clear (source : LineSource a c scope l state count depth code bad)
    (current : RootSplit.Current a t (RootSplit.IndentScan.reset state) count)
    (consumed : Inputs t [("consumed@5293",u64 a.n)]) (heap : Joint.Entry.heap t scope) :
    LineSource a t (clearScope scope) l (RootSplit.IndentScan.reset state) count depth code bad := by
  have fields1 := state_put source.view.fields (field := "seen") (n := 0) (by decide)
  have fields2 := state_put fields1 (field := "first") (n := 0) (by decide)
  have schema1 := Schema.state_put_ok source.view.schema source.view.fields (field := "seen") (n := 0) (by decide)
  have schema2 := Schema.state_put_ok schema1 fields1 (field := "first") (n := 0) (by decide)
  have schema3 := Schema.state_put_ok schema2 fields2 (field := "second") (n := 0) (by decide)
  have params1 := source.view.params.state_put source.view.fields (field := "seen") (value := Val.nat .size 0) (by decide)
  have params2 := params1.state_put fields1 (field := "first") (value := Val.nat .u32 0) (by decide)
  have params3 := params2.state_put fields2 (field := "second") (value := Val.nat .u32 0) (by decide)
  have changed := clear_effect source.view.fields
  have view : RootView a t (clearScope scope) (RootSplit.IndentScan.reset state) count :=
    ⟨current,params3,clear_state source.view.fields,schema3,consumed,
      (changed.machineRead (by decide)).trans source.view.countRead,(changed.machineRead (by decide)).trans source.view.consumed,
      source.view.writableState,source.view.writableCount,source.view.writableConsumed,
      heap.1.trans (congrArg State.mem changed.heap).symm,heap.2.trans (congrArg State.initialized changed.heap).symm⟩
  exact ⟨view,source.line.after (RootRest.local changed (by simp [rootWorkingNames])),
    (changed.machineRead (by decide)).trans source.savedCount,(changed.machineRead (by decide)).trans source.savedDepthRead,
    (changed.machineRead (by decide)).trans source.refusal,(changed.machineRead (by decide)).trans source.badCol,
    source.writableRefusal,source.writableBad⟩

#print axioms clear_source_path
end S6.LexSpans
