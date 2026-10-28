import S6.LexSpans.BeforeIndent

/-!
[inferred] The actual source stack-top reads share S3's initialized Level
prefix, address arithmetic, and count bounds. Numeric comparisons retain the
source size kind and the checked packed 64-bit values.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source indentation stack-top expressions.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem top_indent_source (view : RootView a c scope state count)
    (stack : IndentStack a c a.scratch count paid) :
    ExprPath fullLayouts fullProgram topIndentSource scope
      (Val.nat .size (levelIndent c a.scratch (count-1))) scope := by
  have index := size_sub (layouts := fullLayouts) (p := fullProgram) (ExprPath.var view.countRead)
    (ExprPath.num (k := .size) (n := 1) (by decide))
    (by change count ≤ 9007199254740991; have := stack.2.1; omega) stack.1
  have inside : count-1 < count := by have := stack.1; omega
  have initialized := (RootSplit.Snapshot.copy_reads_initialized stack.2.2.2.1 inside).1
  have load := level_indent_source view.params view.ir.1 view.heap false initialized
    (by have := stack.2.1; omega) index
  simpa only [topIndentSource,topIndexSource,levelIndent,levelName,levelBase,
    RootSplit.Snapshot.levelName,RootSplit.Snapshot.levelBase,Bool.false_eq_true,↓reduceIte,
    Ty.read,Width.bits,Val.nat,IntTy.width,BitVec.ofNat_toNat,BitVec.setWidth_eq,
    recordAddress,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,Nat.mul_comm,
    BitVec.add_assoc,BitVec.add_zero] using load

theorem size_gt_source (left : ExprPath fullLayouts fullProgram lhs scope (Val.nat .size x) scope)
    (right : ExprPath fullLayouts fullProgram rhs scope (Val.nat .size y) scope)
    (smallX : x < 2^64) (smallY : y < 2^64) :
    ExprPath fullLayouts fullProgram (.binary .gt lhs rhs) scope (.bool (decide (y < x))) scope := by
  have path := ExprPath.nat_binary (op := .gt) left right rfl rfl smallX smallY rfl
  simpa only [Val.nat,IntTy.width,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt smallX,Nat.mod_eq_of_lt smallY] using path

theorem indent_depth_test (view : RootView a c scope state count) (flat : state.depth = 0) :
    ExprPath fullLayouts fullProgram indentConditionSource scope (.bool true) scope := by
  have hn : a.n ≤ 16777214 := view.ir.1.1.1.1
  have db : state.depth < 2^64 := by have := view.ir.2.2.2.1.2.2.1; omega
  have path := nat_eq (layouts := fullLayouts) (p := fullProgram)
    (ExprPath.field (state_read (field := "depth") view.fields (by rfl)))
    (ExprPath.num (k := .size) (n := 0) (by decide)) db (by decide)
  simpa only [indentConditionSource,flat,beq_self_eq_true] using path

theorem equal_indentation_source (source : LineSource a c scope l state count depth code bad)
    (stack : IndentStack a c a.scratch count paid) (flat : state.depth = 0) (tab : l.tab = false)
    (equal : levelIndent c a.scratch (count-1) = l.pos-state.base)
    (indentBound : l.pos-state.base < 2^64) :
    ScanLine.Prefix fullLayouts fullProgram [indentStatementSource] scope .normal scope := by
  have top := top_indent_source source.view stack
  have topBound : levelIndent c a.scratch (count-1) < 2^64 := BitVec.isLt _
  have push := size_gt_source (ExprPath.var source.line.indentRead) top indentBound topBound
  have pop := size_lt (ExprPath.var source.line.indentRead) top indentBound topBound
  have pushFalse : ExprPath fullLayouts fullProgram indentPushConditionSource scope (.bool false) scope := by
    simpa only [indentPushConditionSource,equal,Nat.lt_irrefl,decide_false] using push
  have popFalse : ExprPath fullLayouts fullProgram indentPopConditionSource scope (.bool false) scope := by
    simpa only [indentPopConditionSource,equal,Nat.lt_irrefl,decide_false] using pop
  have popPath : ScanLine.Prefix fullLayouts fullProgram [indentPopSource] scope .normal scope := by
    rw [indent_pop_statement_shape]
    exact ScanLine.Prefix.branch popFalse ScanLine.Prefix.nil
  have pushPath : ScanLine.Prefix fullLayouts fullProgram [indentNoTabSource] scope .normal scope := by
    rw [indent_push_statement_shape]
    exact ScanLine.Prefix.elseIf pushFalse popPath
  have tabPath : ScanLine.Prefix fullLayouts fullProgram indentYesSource scope .normal scope := by
    rw [indent_tab_source_shape,indent_tab_statement_shape]
    have tabFalse : ExprPath fullLayouts fullProgram (.var "tab") scope (.bool false) scope :=
      ExprPath.var (by simpa only [tab] using source.line.tabRead)
    exact ScanLine.Prefix.elseIf tabFalse pushPath
  rw [indent_statement_source_shape]
  exact ScanLine.Prefix.branch (indent_depth_test source.view flat) (by simpa only [ite_true,List.append_nil] using tabPath)

theorem push_indentation_source (source : LineSource a c scope l state count depth code bad)
    (stack : IndentStack a c a.scratch count paid) (flat : state.depth = 0) (tab : l.tab = false)
    (larger : levelIndent c a.scratch (count-1) < l.pos-state.base)
    (indentBound : l.pos-state.base < 2^64)
    (body : ScanLine.Prefix fullLayouts fullProgram indentPushSource scope .normal final) :
    ScanLine.Prefix fullLayouts fullProgram [indentStatementSource] scope .normal final := by
  have top := top_indent_source source.view stack
  have test := size_gt_source (ExprPath.var source.line.indentRead) top indentBound (BitVec.isLt _)
  have pushTrue : ExprPath fullLayouts fullProgram indentPushConditionSource scope (.bool true) scope := by
    simpa only [indentPushConditionSource,larger,decide_true] using test
  have pushPath : ScanLine.Prefix fullLayouts fullProgram [indentNoTabSource] scope .normal final := by
    rw [indent_push_statement_shape]
    exact ScanLine.Prefix.elseIf pushTrue (by simpa only [ite_true,List.append_nil] using body)
  have tabPath : ScanLine.Prefix fullLayouts fullProgram indentYesSource scope .normal final := by
    rw [indent_tab_source_shape,indent_tab_statement_shape]
    have tabFalse : ExprPath fullLayouts fullProgram (.var "tab") scope (.bool false) scope :=
      ExprPath.var (by simpa only [tab] using source.line.tabRead)
    exact ScanLine.Prefix.elseIf tabFalse pushPath
  rw [indent_statement_source_shape]
  exact ScanLine.Prefix.branch (indent_depth_test source.view flat) (by simpa only [ite_true,List.append_nil] using tabPath)

#print axioms top_indent_source
end S6.LexSpans
