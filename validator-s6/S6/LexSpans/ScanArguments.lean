import S6.LexSpans.ScanCallee
import S6.LexSpans.SourceHeader
import S6.LexSpans.LineLocals

/-!
[inferred] The real root scan call evaluates b/end/pos, loans the actual State
record, reserves toks, then loans bad_col. No record is reordered at entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — construct the actual scan_line source call entry.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def rootScanScope (s : Scope) (a : EntryInput) (actual : List (String × Val)) (start finish : Nat) : Scope :=
  calleeScope scanLine s.context [("b",.buffer (sourceBuffer a)),("end",Val.nat .size finish),
    ("start",Val.nat .size start),("s",.record actual),("toks",.buffer (Simple.tokenBuffer a)),("bad_col",Val.nat .u32 1)]
def rootScanArgs : List Surface.Expr := [.var "b",.var "end",.var "pos",.var "s",.var "toks",.var "bad_col"]
def rootScanStateBorrow (s : Scope) : Scope := {readBorrow s "b" with loans := "s"::s.loans}
def rootScanTokenBorrow (s : Scope) : Scope :=
  {rootScanStateBorrow s with context := {(rootScanStateBorrow s).context with reservations :=
    ("toks",true)::("b",false)::s.context.reservations}}

theorem root_scan_arguments {start finish : Nat} (params : Parameters a s)
    (stateRead : machineRead s.context s.loans "s" = .ok (.record actual))
    (endRead : machineRead s.context s.loans "end" = .ok (Val.nat .size finish))
    (posRead : machineRead s.context s.loans "pos" = .ok (Val.nat .size start))
    (badRead : machineRead s.context s.loans "bad_col" = .ok (Val.nat .u32 1))
    (stateWritable : s.readonly.contains "s" = false)
    (badWritable : s.readonly.contains "bad_col" = false) :
    ArgumentsPath fullLayouts fullProgram scanLine scanLine.params rootScanArgs [] []
      s.context.reservations s.loans s (rootScanScope s a actual start finish) s.context [("s","s"),("bad_col","bad_col")] := by
  have noState : "s" ∉ s.loans := by simpa using read_loans_free stateRead
  have noBad : "bad_col" ∉ s.loans := by simpa using read_loans_free badRead
  have noReadonlyState : "s" ∉ s.readonly := by simpa using stateWritable
  have noReadonlyBad : "bad_col" ∉ s.readonly := by simpa using badWritable
  have reservedState : machineRead (readBorrow s "b").context (readBorrow s "b").loans "s" = .ok (.record actual) := by
    simp only [readBorrow,machineRead,read_loans_free stateRead,Bool.false_eq_true,↓reduceIte]
    exact read_reserve_record (context_read_of_machine_read stateRead)
  have tokens : machineRead (rootScanStateBorrow s).context (rootScanStateBorrow s).loans "toks" =
      .ok (.buffer (Simple.tokenBuffer a)) := by
    have borrowed := read_borrow_read (region := "b") params.tokens
    simpa only [rootScanStateBorrow,readBorrow,machineRead,List.contains_cons,
      show ("toks" == "s") = false from rfl,Bool.false_or] using borrowed
  have column : machineRead (rootScanTokenBorrow s).context (rootScanTokenBorrow s).loans "bad_col" =
      .ok (Val.nat .u32 1) := by
    simp only [rootScanTokenBorrow,rootScanStateBorrow,readBorrow,machineRead,List.contains_cons,
      show ("s" == "bad_col") = false from rfl,Bool.false_or,read_loans_free badRead,Bool.false_eq_true,↓reduceIte]
    exact read_reserve_scalar _ _ _ (context_read_of_machine_read badRead)
  apply ArgumentsPath.cons (pv := .buffer (sourceBuffer a)) (root := none)
    (borrowed := ("b",false)::s.context.reservations) (borrowedLocals := s.loans) (ExprPath.var params.source) rfl rfl
  apply ArgumentsPath.cons (ExprPath.var (read_borrow_scalar endRead)) rfl rfl
  apply ArgumentsPath.cons (ExprPath.var (read_borrow_scalar posRead)) rfl rfl
  apply ArgumentsPath.cons (pv := .record actual) (root := some "s")
    (borrowed := ("b",false)::s.context.reservations) (borrowedLocals := "s"::s.loans) (ExprPath.var reservedState) rfl (by
      simp [prepareArgument,Surface.Expr.root?,noState,noReadonlyState,readBorrow,Bind.bind,Except.bind,Pure.pure,Except.pure])
  apply ArgumentsPath.cons (pv := .buffer (Simple.tokenBuffer a)) (root := none)
    (borrowed := ("toks",true)::("b",false)::s.context.reservations) (borrowedLocals := "s"::s.loans) (ExprPath.var tokens) rfl (by
      simp [prepareArgument,Surface.Expr.root?,rootScanStateBorrow,readBorrow,Simple.tokenBuffer,params.free,
        Bind.bind,Except.bind,Pure.pure,Except.pure])
  apply ArgumentsPath.cons (pv := Val.nat .u32 1) (root := some "bad_col")
    (borrowed := ("toks",true)::("b",false)::s.context.reservations) (borrowedLocals := "bad_col"::"s"::s.loans) (ExprPath.var column) rfl (by
      simp [prepareArgument,Surface.Expr.root?,rootScanTokenBorrow,rootScanStateBorrow,readBorrow,
        Val.nat,noBad,noReadonlyBad,Bind.bind,Except.bind,Pure.pure,Except.pure])
  exact ArgumentsPath.nil

#print axioms root_scan_arguments
end S6.LexSpans
