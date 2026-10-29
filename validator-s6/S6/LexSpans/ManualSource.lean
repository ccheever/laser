import S6.LexSpans.ManualArithmetic
import S6.LexSpans.StateUpdate
import S6.LexSpans.RootPrefix

/-!
[inferred] The recovery newline reads the complete initialized last Token,
then performs its four stores and the actual move-to-front ntok write.
-- @ref LLP 0002.003.001#8-the-s6-pilot — full manual recovery source path.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open RootSplit.Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def manualStart (s : Scope) (last : Token) : Scope := bind s "last" false (.record (tokenValues last))
def manualStore0 (a : EntryInput) (s : Scope) (ntok : Nat) (last : Token) : Scope :=
  storeField (manualStart s last) (Simple.tokenAddress a ntok 0) (Simple.tokenField "start" 0) (.bits .w32 last.finish)
def manualStore1 (a : EntryInput) (s : Scope) (ntok : Nat) (last : Token) : Scope :=
  storeField (manualStore0 a s ntok last) (Simple.tokenAddress a ntok 4) (Simple.tokenField "end" 4) (.bits .w32 last.finish)
def manualStore2 (a : EntryInput) (s : Scope) (ntok : Nat) (last : Token) : Scope :=
  storeField (manualStore1 a s ntok last) (Simple.tokenAddress a ntok 8) (Simple.tokenField "line" 8) (.bits .w32 last.line)
def manualStores (a : EntryInput) (s : Scope) (ntok : Nat) (last : Token) : Scope :=
  storeField (manualStore2 a s ntok last) (Simple.tokenAddress a ntok 12) (Simple.tokenField "col_kind" 12)
    (.bits .w32 (recoveredToken last).colKind)
def manualFinal (a : EntryInput) (s : Scope) (ntok : Nat) (last : Token) : Scope :=
  putField (manualStores a s ntok last) "s" "ntok" (Val.nat .size (ntok+1))
def manualSource : List Surface.Stmt := [
  .binding false "last" none (.recordIndex "toks" (.binary .sub (.field "s" "ntok") (.num .size 1))),
  .set (.element "toks" (.field "s" "ntok") "start") (.field "last" "end"),
  .set (.element "toks" (.field "s" "ntok") "end") (.field "last" "end"),
  .set (.element "toks" (.field "s" "ntok") "line") (.field "last" "line"),
  .set (.element "toks" (.field "s" "ntok") "col_kind") manualPackedExpr,
  .addAssign (.field "s" "ntok") (.num .size 1)]

theorem manual_source (view : RootView a c source current count)
    (positive : 0 < current.ntok) (inside : current.ntok < a.tokenCapacity) :
    ScanLine.Prefix fullLayouts fullProgram manualSource source .normal
      (manualFinal a source current.ntok (readToken c.state.mem a.tokens (current.ntok-1))) := by
  let last := readToken c.state.mem a.tokens (current.ntok-1)
  have cap : a.tokenCapacity < 9007199254740992 := view.ir.1.1.1.2.2.1
  have hn : a.n ≤ 16777214 := view.ir.1.1.1.1
  have tokens := RootSplit.Structural.root_tokens view.ir.1
  have nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := Simple.token_nowrap tokens
  have alignment : a.tokens.toNat % 4 = 0 :=
    (view.ir.1.1.1.2.2.2.2.2.2.1 _ (Simple.tokenRegion_member a)).2.2
  have number := ExprPath.field (layouts := fullLayouts) (p := fullProgram)
    (state_read view.fields (by rfl : getField (.record (stateFields current)) "ntok" = .ok (Val.nat .size current.ntok)))
  have index := size_sub number (ExprPath.num (k := .size) (n := 1) (by decide)) (by change current.ntok ≤ 9007199254740991; omega) (by omega)
  have load := record_index_source index (nat_value .size (current.ntok-1) (by change current.ntok-1 < 2^64; omega))
    (token_record_read view.params view.ir.1 view.heap view.ir.2.2.2.2.2.1 (by omega : current.ntok-1 < current.ntok))
  have started := view.bind_aux (name := "last") (mutable_ := false) (value := .record (tokenValues last)) (by decide) (by decide)
  have lastRead : machineRead (manualStart source last).context (manualStart source last).loans "last" = .ok (.record (tokenValues last)) := by
    simp only [manualStart,S6.ScanLine.bind,machineRead,view.params.locals "last" (by decide),
      Bool.false_eq_true,↓reduceIte,read_set_record]
  have field (scope : Scope) (read : machineRead scope.context scope.loans "last" = .ok (.record (tokenValues last)))
      (name : String) (v : BitVec 32)
      (lookup : getField (.record (tokenValues last)) name = .ok (.scalar .u32 (.bits .w32 v))) :
      ExprPath fullLayouts fullProgram (.field "last" name) scope (.scalar .u32 (.bits .w32 v)) scope :=
    ExprPath.field (by simp only [read,Bind.bind,Except.bind,lookup])
  have first := token_store_source started.params (field := "start") (off := 0) rfl inside nowrap alignment
    (ExprPath.field (state_read (field := "ntok") started.fields (by rfl))) (field _ lastRead "end" last.finish rfl)
  have f0 := state_store (addr := Simple.tokenAddress a current.ntok 0) (fld := Simple.tokenField "start" 0)
    (value := .bits .w32 last.finish) started.fields
  have second := token_store_source started.params.store (field := "end") (off := 4) rfl inside nowrap alignment
    (ExprPath.field (state_read (field := "ntok") f0 (by rfl))) (field _ (show machineRead (manualStore0 a source current.ntok last).context (manualStore0 a source current.ntok last).loans "last" = _ from lastRead) "end" last.finish rfl)
  have f1 := state_store (addr := Simple.tokenAddress a current.ntok 4) (fld := Simple.tokenField "end" 4)
    (value := .bits .w32 last.finish) f0
  have third := token_store_source started.params.store.store (field := "line") (off := 8) rfl inside nowrap alignment
    (ExprPath.field (state_read (field := "ntok") f1 (by rfl))) (field _ (show machineRead (manualStore1 a source current.ntok last).context (manualStore1 a source current.ntok last).loans "last" = _ from lastRead) "line" last.line rfl)
  have f2 := state_store (addr := Simple.tokenAddress a current.ntok 8) (fld := Simple.tokenField "line" 8)
    (value := .bits .w32 last.line) f1
  have valid : TokenValid a last := view.ir.2.2.2.2.2.1.2.2 (current.ntok-1) (by omega)
  have fourth := token_store_source started.params.store.store.store (field := "col_kind") (off := 12) rfl inside nowrap alignment
    (ExprPath.field (state_read (field := "ntok") f2 (by rfl))) (manual_packed_source (show machineRead (manualStore2 a source current.ntok last).context (manualStore2 a source current.ntok last).loans "last" = _ from lastRead) hn valid)
  have f3 := state_store (addr := Simple.tokenAddress a current.ntok 12) (fld := Simple.tokenField "col_kind" 12)
    (value := .bits .w32 (recoveredToken last).colKind) f2
  have increment : ScanLine.Prefix fullLayouts fullProgram [.addAssign (.field "s" "ntok") (.num .size 1)]
      (manualStores a source current.ntok last) .normal (manualFinal a source current.ntok last) := by
    apply ScanLine.Prefix.addField (s := manualStores a source current.ntok last)
      (value := Val.nat .size (current.ntok+1)) started.writableState
      (state_read (field := "ntok") f3 (by rfl)) ((state_fields f3) "ntok" (Val.nat .size current.ntok) (by simp [stateFields]))
      (ExprPath.num (k := .size) (n := 1) (by decide))
    · exact (checked_nat .size current.ntok 1 (by change current.ntok < 2^64; omega) (by decide)).trans
        (by simp [show current.ntok+1 ≤ IntTy.size.max by change current.ntok+1 ≤ 9007199254740991; omega])
    · exact ScanLine.Prefix.nil
  exact ScanLine.Prefix.binding load (first.append (second.append (third.append (fourth.append increment))))

#print axioms manual_source
end S6.LexSpans
