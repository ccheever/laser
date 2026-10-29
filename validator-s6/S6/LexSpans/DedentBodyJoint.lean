import S6.LexSpans.LineAux
import S6.LexSpans.LineEmit
import S6.LexSpans.RangeJoint
import Validator.Showcase.LexerCore.RootIndentScan.DedentLoop

/-!
[inferred] Each dedent range body applies emit_fields at the real borrowed
Scope; the source j binding and the independent IR cursor update are explicit.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual dedent emission iteration.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def dedentSourceBody : List Surface.Stmt := [.invoke "emit" (emitArgs (.num .u32 8) (.field "s" "base") (.field "s" "base") (.num .size 1))]

def dedentRange : RootRangeCode where
  cursor := "$rangeCursor243"
  start := "$rangeStart241"
  finish := "$rangeEnd242"
  index := "j@7633"
  ann := loopAnn dedentLoop
  body := loopBody dedentLoop
  invariantSite := ⟨"lexer.lsr",271,11,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := rfl
  cursorDecl := rfl

theorem dedent_body_source_joint (helpers : Joint.HelpersReady)
    (ctx : LineContext a c l s count depth) (source : LineSource a c scope l s count depth code bad)
    (stack : IndentStack a c a.scratch count l.pos) (held : Inputs c (indentHeld indent))
    (rangeInputs : Inputs c (dedentRange.inputs 0 i available))
    (credit : Credit a s.ntok (available-i)) (more : i < available) (limit : available ≤ 5793)
    (todo : c.todo = .stmt (loopBody dedentLoop)::rest) :
    ∃ t final, Path a c t ∧ t.todo = rest ∧
      LineContext a t l (RootSplit.Structural.emitted s) count depth ∧
      LineSource a t final l (RootSplit.Structural.emitted s) count depth code bad ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld indent) ∧
      Inputs t (dedentRange.inputs 0 (i+1) available) ∧
      Credit a (RootSplit.Structural.emitted s).ntok (available-(i+1)) ∧
      BodyPath fullLayouts fullProgram dedentSourceBody (put scope "j" (Val.nat .size i)) .normal final := by
  have params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ dedentProtected := by
    simp [LaserFragment.fn_935,paramNames,dedentProtected,tabProtected]
  have envInputs : Inputs c [("s@5117.base",u64 s.base)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact ctx.current.2.2.2.2.1 _ (by simp [LexState.values])
  obtain ⟨arguments,p1,todo1,frame1,callers1,effect1,agree1⟩ := focus_read_path a c dedentCallRoute
    (loopBody dedentLoop) rest ctx.current.2.1 todo (agrees_of_inputs envInputs) (by intro n member; exact List.mem_append_left _ (params n member))
    (level_lengths_sound ctx.current.1) (by intro state name idx field j value check mem initialized evaluated fetched; contradiction)
    (dedent_arguments_exec s.base rest)
  have ctx1 := ctx.read_same p1 effect1 (by simp [dedentArgsProtected,dedentProtected,tabProtected,LexState.values,LexState.names])
    (by simp [carryNames,dedentArgsProtected,dedentProtected,tabProtected])
  have stack1 := read_stack_move effect1 stack
  have held1 := read_inputs effect1 frame1 held (by simp [indentHeld,dedentArgsProtected,dedentProtected,tabProtected])
  have range1 := read_inputs effect1 frame1 rangeInputs (by simp [dedentRange,RootRangeCode.inputs,dedentArgsProtected,dedentProtected,tabProtected])
  have args : Inputs arguments [("$callArgument244",u32 8),("$callArgument245",u64 s.base),
      ("$callArgument246",u64 s.base),("$callArgument247",u64 1)] := by
    apply inputs_of_agrees agree1
    simp [dedentArgsEnv,Symbolic.read,Option.toExcept]
  let entered := put scope "j" (Val.nat .size i)
  have enteredSource := source.aux (final := entered) (S6.ScanLine.LocalEffect.put (by simp))
  have source1 := enteredSource.read frame1 callers1
    (RootPhysical.restrict_read_effect effect1 (by simp [RootPhysical.keep,dedentArgsProtected,dedentProtected,tabProtected,LexState.names]))
  let callBase := {arguments with todo := .stmt dedentIncrement::rest}
  have basePath : ExprPath fullLayouts fullProgram (.field "s" "base") (emitBorrow entered) (Val.nat .size s.base) (emitBorrow entered) :=
    ExprPath.field (state_read (state_emit_borrow source1.view.fields) (by rfl))
  obtain ⟨emitted,emitScope,called,emitEffect,source2,stack2,reads2,emitSource,other,loans,readonly⟩ :=
    line_emit_joint helpers (source1.with_todo (todo := callBase.todo)) stack1
      8 s.base s.base 1 (available-i) "$callArgument244" "$callArgument245" "$callArgument246" "$callArgument247"
      ⟨"lexer.lsr",272,13,[]⟩ credit (by omega) (Nat.le_refl _) ctx.current.2.2.2.1.2.2.2.2.1
      (by omega) (by simp) (by intro _; omega) args
      (ExprPath.num (k := .u32) (n := 8) (by decide)) basePath basePath (ExprPath.num (k := .size) (n := 1) (by decide))
  have callShape : {arguments with todo := .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument244"),
      .value (.local "$callArgument245"),.value (.local "$callArgument246"),.value (.local "$callArgument247"),.inout (LexState.names "s@5117")]
      ⟨"lexer.lsr",272,13,[]⟩)::callBase.todo} = arguments := by
    apply Split.restore_todo
    simpa only [dedent_call_shape] using todo1
  have p2 : Path a arguments emitted := by
    simpa only [callShape] using RootSplit.Structural.path_of_checked called
      (emitEffect.weaken (fun _ wrote => RootSplit.Structural.token_writes_root (by
        have h := credit.1
        have inc : (if s.nref = 0 then 1 else 0) ≤ 1 := by split <;> omega
        omega) wrote))
  have todo2 : emitted.todo = .stmt dedentIncrement::rest := by cases called.segment <;> assumption
  have ctx2 := ctx1.token_move p2 source2.view.ir emitEffect source2.view.ir.2.2.2.1.1
    (fun name member => reads2 name (by simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have held2 : Inputs emitted (indentHeld indent) := by
    intro nv member
    rw [reads2 nv.1 (by simp only [indentHeld,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl <;> simp)]
    exact held1 nv member
  have range2 : Inputs emitted (dedentRange.inputs 0 i available) := by
    intro nv member
    rw [reads2 nv.1 (by simp only [dedentRange,RootRangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl <;> simp)]
    exact range1 nv member
  have cursor : Inputs emitted [("$rangeCursor243",u64 i)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact range2 _ (by simp [dedentRange,RootRangeCode.inputs])
  obtain ⟨t,p3,todo3,frame3,callers3,effect3,agree3⟩ := scalar_path a emitted dedentIncrement rest
    ctx2.current.2.1 todo2 (agrees_of_inputs cursor) params (dedent_increment_exec i (by omega))
  have ctx3 := ctx2.read_same p3 (ReadEffect.localUpdate effect3)
    (by simp [dedentArgsProtected,dedentProtected,tabProtected,LexState.values,LexState.names]) (by simp [carryNames,dedentArgsProtected,dedentProtected,tabProtected])
  have finalSource := source2.read frame3 callers3
    (RootPhysical.restrict_read_effect (ReadEffect.localUpdate effect3) (by simp [RootPhysical.keep,dedentProtected,tabProtected,LexState.names]))
  have finalRange : Inputs t (dedentRange.inputs 0 (i+1) available) := by
    intro nv member
    simp only [dedentRange,RootRangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact agree3 _ _ (by simp [Symbolic.read,Option.toExcept])
    · exact local_inputs effect3 frame3 (show Inputs emitted [("$rangeStart241",u64 0)] from by
        intro nv member; cases List.mem_singleton.mp member
        exact range2 _ (by simp [dedentRange,RootRangeCode.inputs])) (by simp [dedentProtected]) _ (by simp)
    · exact local_inputs effect3 frame3 (show Inputs emitted [("$rangeEnd242",u64 available)] from by
        intro nv member; cases List.mem_singleton.mp member
        exact range2 _ (by simp [dedentRange,RootRangeCode.inputs])) (by simp [dedentProtected]) _ (by simp)
  have credit2 : Credit a (RootSplit.Structural.emitted s).ntok (available-(i+1)) := by
    refine ⟨?_,credit.2⟩
    have := credit.1
    simp only [RootSplit.Structural.emitted]
    split <;> omega
  exact ⟨t,emitScope,p1.trans (p2.trans p3),todo3,ctx3,finalSource,
    read_stack_move (ReadEffect.localUpdate effect3) stack2,
    local_inputs effect3 frame3 held2 (by simp [indentHeld,dedentProtected]),finalRange,credit2,emitSource.to_path⟩

#print axioms dedent_body_source_joint
end S6.LexSpans
