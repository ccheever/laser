import S6.LexSpans.PopDedentJoint

/-!
[inferred] The smaller-indent arm is selected at the real pre-pop Scope. The
source continuation follows the conditional without reconstructing any record.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual enclosing pop conditional.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem pop_outer_source (source : LineSource a c scope l state count depth code bad)
    (stack : IndentStack a c a.scratch count paid) (flat : state.depth = 0) (tab : l.tab = false)
    (smaller : l.pos-state.base < levelIndent c a.scratch (count-1)) (indentBound : l.pos-state.base < 2^64)
    (body : ScanLine.Prefix fullLayouts fullProgram (indentPopBodySource ++ suffix) scope flow final) :
    ScanLine.Prefix fullLayouts fullProgram ([indentStatementSource] ++ suffix) scope flow final := by
  have top := top_indent_source source.view stack
  have topBound : levelIndent c a.scratch (count-1) < 2^64 := BitVec.isLt _
  have push := size_gt_source (ExprPath.var source.line.indentRead) top indentBound topBound
  have pop := size_lt (ExprPath.var source.line.indentRead) top indentBound topBound
  have pushFalse : ExprPath fullLayouts fullProgram indentPushConditionSource scope (.bool false) scope := by
    simpa only [indentPushConditionSource,show ¬levelIndent c a.scratch (count-1) < l.pos-state.base from Nat.lt_asymm smaller,decide_false] using push
  have popTrue : ExprPath fullLayouts fullProgram indentPopConditionSource scope (.bool true) scope := by
    simpa only [indentPopConditionSource,smaller,decide_true] using pop
  have tabFalse : ExprPath fullLayouts fullProgram (.var "tab") scope (.bool false) scope :=
    ExprPath.var (by simpa only [tab] using source.line.tabRead)
  rw [indent_statement_source_shape]
  apply ScanLine.Prefix.branch (indent_depth_test source.view flat)
  simp only [ite_true]
  rw [indent_tab_source_shape,indent_tab_statement_shape]
  apply ScanLine.Prefix.elseIf tabFalse
  simp only [Bool.false_eq_true,↓reduceIte,List.singleton_append]
  rw [indent_push_statement_shape]
  apply ScanLine.Prefix.elseIf pushFalse
  simp only [Bool.false_eq_true,↓reduceIte,List.singleton_append]
  rw [indent_pop_statement_shape]
  apply ScanLine.Prefix.branch popTrue
  simpa only [ite_true,List.append_eq,List.nil_append] using body

theorem pop_source_joint (a : EntryInput) (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (c : Config) (l : Line) (state : LexState) (depth : Nat)
    (ready : SnapshotReady a c l state depth) (source : BeforeIndent a c scope l state depth)
    (flat : state.depth=0) (tab : l.tab=false)
    (smaller : l.pos-state.base < levelIndent c a.scratch (l.header.count-1)) :
    ∃ t after count refusal badCol final, Path a c t ∧ ScannedReady a t l after count depth refusal badCol ∧
      LineSource a t final l after count depth refusal badCol ∧
      ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal final := by
  obtain ⟨t,after,count,code,bad,final,path,scanned,finalSource,body⟩ :=
    pop_dedent_source_joint a helpers scan c l state depth ready source.bind_bad flat tab smaller
  have outer := pop_outer_source source.bind_bad ready.2.2.2.2.2.2.2.1 flat tab smaller (changed_indent_bound ready) body
  exact ⟨t,after,count,code,bad,final,path,scanned,finalSource,bind_bad_source.append outer⟩

#print axioms pop_source_joint
end S6.LexSpans
