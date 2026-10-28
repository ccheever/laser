import S6.LexSpans.PopIRView
import S6.LexSpans.TopSource

/-!
[inferred] Pop source conditions and annotations use the actual count and
saved_count locals. One body reads the initialized top attribute, then updates
only only_attributes, count, and popped in the original evaluation order.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source pop loop values and body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem sub_local_prefix (allowed : (scope.readonly.contains name || scope.loans.contains name) = false)
    (read : scope.context.read name = .ok x) (rhs : ExprPath fullLayouts fullProgram expr scope y middle)
    (difference : checkedBinary .sub x y = .ok value)
    (tail : ScanLine.Prefix fullLayouts fullProgram suffix (put middle name value) flow final) :
    ScanLine.Prefix fullLayouts fullProgram (.subAssign (.local name) expr::suffix) scope flow final := by
  intro rest out done continuation
  exact BodyPath.subLocal allowed read rhs difference (tail rest out done continuation)

def popSourceInvariants : List Surface.Expr := [.binary .andThen
  (.binary .andThen (.binary .ge (.var "count") (.num .size 1)) (.binary .le (.var "count") (.var "saved_count")))
  (.binary .le (.var "saved_count") (.num .size 5793))]
def popSourceBody : List Surface.Stmt := [
  .set (.local "only_attributes") (.element "levels" topIndexSource "attributes"),
  .subAssign (.local "count") (.num .size 1),.addAssign (.local "popped") (.num .size 1)]

theorem pop_source_shape : indentPopBodySource[2]? = some
    (.annotatedLoop indentPopConditionSource popSourceInvariants (.var "count") popSourceBody) := rfl

structure PopSource (a : EntryInput) (c : Config) (scope : Scope) (l : RootSplit.Line)
    (state : LexState) (count depth code bad popped : Nat) (flag : Bool) : Prop where
  line : LineSource a c scope l state count depth code bad
  poppedRead : machineRead scope.context scope.loans "popped" = .ok (Val.nat .size popped)
  flagRead : machineRead scope.context scope.loans "only_attributes" = .ok (.bool flag)
  writablePopped : (scope.readonly.contains "popped" || scope.loans.contains "popped") = false
  writableFlag : (scope.readonly.contains "only_attributes" || scope.loans.contains "only_attributes") = false

theorem PopSource.with_todo (source : PopSource a c scope l state count depth code bad popped flag) :
    PopSource a {c with todo := todo} scope l state count depth code bad popped flag :=
  ⟨source.line.with_todo,source.poppedRead,source.flagRead,source.writablePopped,source.writableFlag⟩

theorem pop_test_source (source : PopSource a c scope l state count depth code bad popped flag)
    (stack : IndentStack a c a.scratch count paid) (indentBound : l.pos-state.base < 2^64) :
    ExprPath fullLayouts fullProgram indentPopConditionSource scope
      (.bool (decide (l.pos-state.base < levelIndent c a.scratch (count-1)))) scope :=
  size_lt (ExprPath.var source.line.line.indentRead) (top_indent_source source.line.view stack) indentBound (BitVec.isLt _)

theorem pop_invariants_source (source : PopSource a c scope l state count depth code bad popped flag)
    (positive : 1 ≤ count) (within : count ≤ l.header.count) (bound : l.header.count ≤ 5793) :
    ClausesHold fullLayouts fullProgram popSourceInvariants scope := by
  intro clause member
  cases List.mem_singleton.mp member
  have small : count < 2^64 := by omega
  have savedSmall : l.header.count < 2^64 := by omega
  have first := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .ge)
    (ExprPath.var source.line.view.countRead) (ExprPath.num (k := .size) (n := 1) (by decide)) rfl rfl small (by decide) rfl
  have second := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var source.line.view.countRead) (ExprPath.var source.line.savedCount) rfl rfl small savedSmall rfl
  have third := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var source.line.savedCount) (ExprPath.num (k := .size) (n := 5793) (by decide)) rfl rfl savedSmall (by decide) rfl
  exact ExprPath.andThen (ExprPath.andThen
    (expr_result (other := .bool true) first (by simp [positive]))
    (expr_result (other := .bool true) second (by simp [within])))
    (expr_result (other := .bool true) third (by simp [bound]))

def popFlagScope (scope : Scope) (flag : Bool) : Scope := put scope "only_attributes" (.bool flag)
def popCountScope (scope : Scope) (count : Nat) (flag : Bool) : Scope :=
  put (popFlagScope scope flag) "count" (Val.nat .size (count-1))
def popBodyScope (scope : Scope) (count popped : Nat) (flag : Bool) : Scope :=
  put (popCountScope scope count flag) "popped" (Val.nat .size (popped+1))

theorem pop_body_effect : S6.ScanLine.LocalEffect ["only_attributes","count","popped"] scope (popBodyScope scope count popped flag) :=
  (S6.ScanLine.LocalEffect.put (by simp)).trans
    ((S6.ScanLine.LocalEffect.put (by simp)).trans (S6.ScanLine.LocalEffect.put (by simp)))

theorem pop_body_source (source : PopSource a c scope l state count depth code bad popped flag)
    (stack : IndentStack a c a.scratch count paid) (nonroot : 2 ≤ count) (poppedBound : popped ≤ 5793) :
    ScanLine.Prefix fullLayouts fullProgram popSourceBody scope .normal
      (popBodyScope scope count popped (RootSplit.IndentScan.levelAttribute a c (count-1))) := by
  have cap := stack.2.1
  have index := size_sub (layouts := fullLayouts) (p := fullProgram) (ExprPath.var source.line.view.countRead)
    (ExprPath.num (k := .size) (n := 1) (by decide)) (by change count ≤ 9007199254740991; omega) (by omega)
  have initialized : initializedRange c.state (recordAddress a.scratch (count-1) 8) 1 = true := by
    have bit := stack.2.2.2.1 (count-1) (by omega) 8 (by decide)
    simpa [initializedRange,recordAddress,BitVec.ofNat_add,BitVec.ofNat_toNat,
      BitVec.setWidth_eq,Nat.mul_comm,BitVec.add_assoc] using bit
  have attrValue := level_attributes_source source.line.view.params source.line.view.ir.1 source.line.view.heap false
    initialized (by omega) index
  have attributePath : ExprPath fullLayouts fullProgram (.element "levels" topIndexSource "attributes") scope
      (.bool (RootSplit.IndentScan.levelAttribute a c (count-1))) scope := by
    simpa only [topIndexSource,levelName,levelBase,RootSplit.Snapshot.levelName,RootSplit.Snapshot.levelBase,
      Bool.false_eq_true,↓reduceIte,RootSplit.IndentScan.levelAttribute,recordAddress,BitVec.ofNat_add,
      BitVec.ofNat_toNat,BitVec.setWidth_eq,Nat.mul_comm,BitVec.add_assoc] using attrValue
  let value := RootSplit.IndentScan.levelAttribute a c (count-1)
  have first : ScanLine.Prefix fullLayouts fullProgram [popSourceBody[0]] scope .normal (popFlagScope scope value) :=
    ScanLine.Prefix.setLocal source.writableFlag attributePath ScanLine.Prefix.nil
  have countRead : machineRead (popFlagScope scope value).context (popFlagScope scope value).loans "count" = .ok (Val.nat .size count) :=
    (read_put_other (by decide : "count" ≠ "only_attributes")).trans source.line.view.countRead
  have second : ScanLine.Prefix fullLayouts fullProgram [popSourceBody[1]] (popFlagScope scope value) .normal (popCountScope scope count value) := by
    apply sub_local_prefix (scope := popFlagScope scope value) (value := Val.nat .size (count-1))
      source.line.view.writableCount (context_read_of_machine_read countRead) (ExprPath.num (k := .size) (n := 1) (by decide))
    · exact (checked_nat .size count 1 (by change count < 2^64; omega) (by decide)).trans (by simp [show 1 ≤ count by omega])
    · exact ScanLine.Prefix.nil
  have poppedRead : machineRead (popCountScope scope count value).context (popCountScope scope count value).loans "popped" = .ok (Val.nat .size popped) :=
    (read_put_other (by decide : "popped" ≠ "count")).trans
      ((read_put_other (by decide : "popped" ≠ "only_attributes")).trans source.poppedRead)
  have third : ScanLine.Prefix fullLayouts fullProgram [popSourceBody[2]] (popCountScope scope count value) .normal (popBodyScope scope count popped value) :=
    add_local_size (s := popCountScope scope count value) poppedRead source.writablePopped
      (by change popped+1 ≤ 9007199254740991; omega) (by decide) ScanLine.Prefix.nil
  exact first.append (second.append third)

#print axioms pop_body_source
end S6.LexSpans
