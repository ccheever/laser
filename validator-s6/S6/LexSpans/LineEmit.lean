import S6.LexSpans.EmitJoint
import S6.LexSpans.LineSource

/-!
[inferred] Line emissions preserve the actual source coordinate and refusal
locals while updating only the token prefix and State's ntok field.
-- @ref LLP 0002.003.001#8-the-s6-pilot — structural line emits through emit_fields.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem line_emit_joint (helpers : Joint.HelpersReady) (source : LineSource a c scope l current count depth code bad)
    (stack : IndentStack a c a.scratch count paid)
    (kind first last col available : Nat) (arg0 arg1 arg2 arg3 : Name) (site : Site)
    (credit : Credit a current.ntok available)
    (kindBound : kind ≤ 41) (ordered : first ≤ last) (bound : last ≤ a.n)
    (lower : 1 ≤ col) (upper : col+(last-first) ≤ a.n+1) (space : current.nref=0 → 1 ≤ available)
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 first),(arg2,u64 last),(arg3,u64 col)])
    (kindPath : ExprPath fullLayouts fullProgram kindExpr (emitBorrow scope) (Val.nat .u32 kind) (emitBorrow scope))
    (firstPath : ExprPath fullLayouts fullProgram firstExpr (emitBorrow scope) (Val.nat .size first) (emitBorrow scope))
    (lastPath : ExprPath fullLayouts fullProgram lastExpr (emitBorrow scope) (Val.nat .size last) (emitBorrow scope))
    (colPath : ExprPath fullLayouts fullProgram colExpr (emitBorrow scope) (Val.nat .size col) (emitBorrow scope)) :
    ∃ t final,
      Checked lexerS3 a (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
        .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] t ∧
      Effect lexSpansFn c t (TokenRange a current.ntok (if current.nref=0 then 1 else 0)) ∧
      LineSource a t final l (RootSplit.Structural.emitted current) count depth code bad ∧
      IndentStack a t a.scratch count paid ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      ScanLine.Prefix fullLayouts fullProgram [.invoke "emit" (emitArgs kindExpr firstExpr lastExpr colExpr)] scope .normal final ∧
      (∀ name, name ≠ "s" → machineRead final.context final.loans name = machineRead scope.context scope.loans name) ∧
      final.loans = scope.loans ∧ final.readonly = scope.readonly := by
  obtain ⟨t,final,checked,effect,view,stack,other,body,sourceOther,loans,readonly⟩ :=
    root_emit_joint helpers source.view stack kind first last col available arg0 arg1 arg2 arg3 site credit
      kindBound ordered bound lower upper space arguments kindPath firstPath lastPath colPath
  have line : LineLocals final l.pos l.finish l.next l.tab (l.pos-(RootSplit.Structural.emitted current).base) :=
    source.line.after (fun name absent => sourceOther name (fun same => absent (by simp [rootWorkingNames,same])))
  have finalSource : LineSource a t final l (RootSplit.Structural.emitted current) count depth code bad :=
    ⟨view,line,(sourceOther "saved_count" (by decide)).trans source.savedCount,
      (sourceOther "saved_depth" (by decide)).trans source.savedDepthRead,
      (sourceOther "refusal" (by decide)).trans source.refusal,(sourceOther "bad_col" (by decide)).trans source.badCol,
      (by simpa only [loans,readonly] using source.writableRefusal),
      (by simpa only [loans,readonly] using source.writableBad)⟩
  exact ⟨t,final,checked,effect,finalSource,stack,other,body,sourceOther,loans,readonly⟩


#print axioms line_emit_joint
end S6.LexSpans
