import S6.LexSpans.EmitCall
import S6.LexSpans.SourceHeader
import Validator.Showcase.LexerCore.RootStructural.Newline

/-!
[inferred] Every root emit is composed at its actual Scope through the
emit_fields joint. The root view keeps all non-State locals and permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared root emit_fields caller rule.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem state_emit_borrow (fields : Joint.FieldEntry.state s current) :
    Joint.FieldEntry.state (emitBorrow s) current := by
  obtain ⟨actual,read,agree⟩ := fields
  refine ⟨actual,?_,agree⟩
  simp only [emitBorrow,machineRead,read_loans_free read,Bool.false_eq_true,↓reduceIte]
  exact read_reserve_record (context_read_of_machine_read read)

theorem root_emit_joint (helpers : Joint.HelpersReady) (view : RootView a c source current count)
    (stack : IndentStack a c a.scratch count paid)
    (kind first last col available : Nat) (arg0 arg1 arg2 arg3 : Name) (site : Site)
    (credit : Credit a current.ntok available)
    (kindBound : kind ≤ 41) (ordered : first ≤ last) (bound : last ≤ a.n)
    (lower : 1 ≤ col) (upper : col+(last-first) ≤ a.n+1) (space : current.nref=0 → 1 ≤ available)
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 first),(arg2,u64 last),(arg3,u64 col)])
    (kindPath : ExprPath fullLayouts fullProgram kindExpr (emitBorrow source) (Val.nat .u32 kind) (emitBorrow source))
    (firstPath : ExprPath fullLayouts fullProgram firstExpr (emitBorrow source) (Val.nat .size first) (emitBorrow source))
    (lastPath : ExprPath fullLayouts fullProgram lastExpr (emitBorrow source) (Val.nat .size last) (emitBorrow source))
    (colPath : ExprPath fullLayouts fullProgram colExpr (emitBorrow source) (Val.nat .size col) (emitBorrow source)) :
    ∃ t final,
      Checked lexerS3 a (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
        .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) c .normal [] t ∧
      Effect lexSpansFn c t (TokenRange a current.ntok (if current.nref=0 then 1 else 0)) ∧
      RootView a t final (RootSplit.Structural.emitted current) count ∧
      IndentStack a t a.scratch count paid ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      ScanLine.Prefix fullLayouts fullProgram [.invoke "emit" (emitArgs kindExpr firstExpr lastExpr colExpr)] source .normal final ∧
      (∀ name, name ≠ "s" → machineRead final.context final.loans name = machineRead source.context source.loans name) ∧
      final.loans = source.loans ∧ final.readonly = source.readonly := by
  obtain ⟨t,final,checked,effect,call,fields,schema,params,shared,inputs,prefix_,other,sourceOther,loans,readonly,live,src,tokens⟩ :=
    emit_call_joint helpers a c source current kind first last col available arg0 arg1 arg2 arg3 site
      view.ir.2.1 (RootPhysical.root_source view.ir.1) (RootSplit.Structural.root_tokens view.ir.1)
      view.ir.2.2.2.1 view.ir.2.2.2.2.2.1 credit kindBound ordered bound lower upper space
      view.ir.2.2.2.2.1.append.1 (arguments (arg0,u32 kind) (by simp)) (arguments (arg1,u64 first) (by simp))
      (arguments (arg2,u64 last) (by simp)) (arguments (arg3,u64 col) (by simp))
      view.params view.fields view.schema view.writableState kindPath firstPath lastPath colPath view.heap
  have currentT := RootSplit.Structural.current_after_emit view.ir effect checked.immutable inputs prefix_ other
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [other "consumed@5293" (by decide)]
    exact view.irConsumed ("consumed@5293",u64 a.n) (by simp)
  have finalView : RootView a t final (RootSplit.Structural.emitted current) count :=
    ⟨currentT,params,fields,schema,consumed,(sourceOther "count" (by decide)).trans view.countRead,
      (sourceOther "consumed" (by decide)).trans view.consumed,
      (by simpa only [loans,readonly] using view.writableState),
      (by simpa only [loans,readonly] using view.writableCount),
      (by simpa only [loans,readonly] using view.writableConsumed),shared.1,shared.2.1⟩
  exact ⟨t,final,checked,effect,finalView,RootSplit.Structural.stack_after_token view.ir.1 effect prefix_.1 stack,
    other,ScanLine.Prefix.invoke call ScanLine.Prefix.nil,sourceOther,loans,readonly⟩

#print axioms root_emit_joint
end S6.LexSpans
