import S6.ScanLine.QuoteArmSource
import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteArm

/-!
[inferred] The selected quoted-string arm composes initialization, one shared
joint loop and the closing/refusal tail. No helper body is reproved.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete selected-arm correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Hoare.CoreRules Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem quote_arm_joint (_callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (pos finish : Nat)
    (src : Source a c) (live : LiveFrame scanLineFn c)
    (input : Inputs c [("i@1393",u64 pos),("end@1289",u64 finish)])
    (header : CursorScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : pos < finish) (bound : finish ≤ a.n) :
    ∃ (t : Config) (final : Scope) (mode : CoreRules.Symbolic.Flow) (sourceMode : Surface.Flow) (next : Nat),
      CoreRules.Checked lexerS3 a quoteArm c mode.exit mode.values t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      CoreRules.ReadEffect quoteKeep c.frame c.state t.state ∧ LiveFrame scanLineFn t ∧ Source a t ∧
      Prefix fullLayouts fullProgram quoted s sourceMode final ∧ Flows mode sourceMode ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧ CursorScope a final next finish ∧
      pos < next ∧ next ≤ finish ∧ t.frame.read t.state "i@1393" = .ok (u64 next) ∧
      (mode = .normal → t.frame.read t.state "kind@1773" = .ok (u32 3) ∧
        machineRead final.context final.loans "kind" = .ok (Val.nat .u32 3)) ∧
      (mode = .normal ∨ mode = .returned [u32 4] ∨ mode = .returned [u32 5]) ∧ LocalEffect quotePrivate s final := by
  have hn := header.view.maxInput
  let tailIR : Validator.Showcase.FragmentV1.Stmt := .seq (.seq quoteClosed quoteLoop) quoteAfterLoop
  let d0 := {c with todo := .stmt tailIR :: c.todo}
  obtain ⟨r,init,fr,er,ar⟩ := read_exec (c := d0) src (Split.live_todo live _) input (quote_init_run (by omega))
  have lr := read_live (Split.live_todo live d0.todo) fr (quote_scope init) er
  have sr := Scan.source_of_read src fr er
  let d1 := {r with todo := .stmt quoteLoop :: .stmt quoteAfterLoop :: c.todo}
  have closedInputs : Inputs d1 (closedInput pos finish) := by
    intro nv member
    simp only [closedInput,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ar _ _ rfl
  obtain ⟨u,closed,fu,eu,au⟩ := read_exec (c := d1) sr (Split.live_todo lr _) closedInputs quote_closed_run
  have lu := read_live (Split.live_todo lr d1.todo) fu (quote_scope closed) eu
  have su := Scan.source_of_read sr fu eu
  let loopBase := {u with todo := .stmt quoteAfterLoop :: c.todo}
  have qInputs : Inputs loopBase (quoteEnv (pos+1) finish) := by
    intro nv member
    simp only [quoteEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact au _ _ rfl
  have qFacts : QuoteFrame a finish loopBase (pos+1) := ⟨su,Split.live_todo lu _,qInputs⟩
  have initialEffect : CoreRules.ReadEffect quoteKeep c.frame c.state u.state :=
    er.trans (by simpa only [fr,d0,d1] using eu)
  have initialShared : SharedStateAgree scanLineFn loopBase.frame loopBase.state (quoteInitial s pos).context := by
    change SharedStateAgree scanLineFn u.frame u.state (quoteInitial s pos).context
    rw [fu,fr]
    exact shared_read_effect (quote_initial_shared shared)
      (restrict_read initialEffect (fun _ member => List.mem_append_left _ member))
  obtain ⟨v,afterScope,next,flag,mode,sourceMode,loop,fv,cv,ev,loopShared,afterHeader,
    cursorRead,endRead,closedRead,lower,upper,outcome,flows,sourceLoop,loopScopeEffect⟩ :=
    quote_loop_joint qFacts (quote_initial_header header) initialShared (by omega) bound
  have pair : CoreRules.Checked lexerS3 a (.seq quoteClosed quoteLoop)
      {r with todo := .stmt quoteAfterLoop :: c.todo} mode.exit mode.values v :=
    CoreRules.checked_seq closed loop
  have prefixEffect : CoreRules.ReadEffect quoteKeep c.frame c.state v.state :=
    initialEffect.trans (by simpa only [loopBase,fu,fr,d0,d1] using ev)
  have frameVC : v.frame = c.frame := fv.trans (fu.trans fr)
  have loopState : SharedStateAgree scanLineFn c.frame v.state afterScope.context := by
    simpa only [loopBase,fu,fr,d0,d1] using loopShared
  have sv := Scan.source_of_read su fv ev
  have lv := read_live qFacts.live fv cv ev
  have initSource := quote_initial_source header inside bound
  rcases outcome with ⟨rfl,rest⟩ | returned
  · cases flows with
    | normal =>
      have afterInputs : Inputs v (afterEnv flag next finish) := by
        intro nv member
        simp only [afterEnv,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl <;> assumption
      let afterBase := {v with todo := c.todo}
      obtain ⟨t,after,ft,et,afterAgree⟩ := read_exec (c := afterBase) sv (Split.live_todo lv _) afterInputs (quote_after_run flag)
      have both := CoreRules.checked_seq (c := {r with todo := c.todo}) pair after
      have whole : CoreRules.Checked lexerS3 a quoteArm c
          (if flag then .normal else .returned) (if flag then [] else [u32 5]) t := by
        rw [quote_arm_shape]
        cases flag <;> exact CoreRules.checked_seq init both
      have effect := prefixEffect.trans (by simpa only [afterBase,frameVC] using et)
      have frame := ft.trans frameVC
      have afterEffect : CoreRules.ReadEffect quoteKeep c.frame v.state t.state := by
        simpa only [afterBase,frameVC] using et
      have finalShared : SharedStateAgree scanLineFn c.frame t.state (quoteAfterScope afterScope flag).context :=
        shared_read_effect (quote_after_shared loopState)
          (restrict_read afterEffect (fun _ member => List.mem_append_left _ member))
      have source : Prefix fullLayouts fullProgram quoted s (quoteAfterFlow flag) (quoteAfterScope afterScope flag) := by
        have joined := initSource.append (sourceLoop.append (quote_after_source afterHeader))
        simpa only [quoted_shape,quoteAfterSource,List.append_eq,List.cons_append,List.nil_append] using joined
      have flowEq : Flows (if flag then .normal else .returned [u32 5]) (quoteAfterFlow flag) := by
        cases flag
        · exact .returned rfl
        · exact .normal
      have checked : CoreRules.Checked lexerS3 a quoteArm c
          (if flag then CoreRules.Symbolic.Flow.normal else .returned [u32 5]).exit
          (if flag then CoreRules.Symbolic.Flow.normal else .returned [u32 5]).values t := by
        cases flag <;> exact whole
      refine ⟨t,quoteAfterScope afterScope flag,_,quoteAfterFlow flag,next,checked,frame,quote_scope whole,effect,
        read_live live frame (quote_scope whole) effect,Scan.source_of_read sv ft et,source,flowEq,finalShared,
        quote_after_header afterHeader,by omega,upper,?_,?_,?_,
        quote_initial_effect.trans (loopScopeEffect.trans quote_after_effect)⟩
      · exact afterAgree _ _ (by cases flag <;> rfl)
      · cases flag
        · intro bad; cases bad
        · intro _; exact ⟨afterAgree _ _ rfl,quote_after_kind afterHeader⟩
      · cases flag
        · exact Or.inr (Or.inr rfl)
        · exact Or.inl rfl
  · subst mode
    cases flows with
    | @returned result values sameValues =>
      have tailPath : CoreRules.Checked lexerS3 a tailIR {r with todo := c.todo} .returned [u32 4] v :=
        CoreRules.checked_seq_exit pair (by decide)
      have whole : CoreRules.Checked lexerS3 a quoteArm c .returned [u32 4] v := by
        have shape : quoteArm = .seq quoteInitialization tailIR := rfl
        rw [shape]
        exact CoreRules.checked_seq init tailPath
      have source : Prefix fullLayouts fullProgram quoted s (.returned result) afterScope := by
        have joined := initSource.append (Prefix.append_exit (suffix := quoteAfterSource) sourceLoop (by intro bad; cases bad))
        simpa only [quoted_shape,quoteAfterSource,List.append_eq,List.cons_append,List.nil_append] using joined
      exact ⟨v,afterScope,.returned [u32 4],.returned result,next,whole,frameVC,quote_scope whole,prefixEffect,
        lv,sv,source,.returned sameValues,loopState,afterHeader.cursor_scope,by omega,upper,cursorRead,
        (by intro bad; cases bad),Or.inr (Or.inl rfl),quote_initial_effect.trans loopScopeEffect⟩

#print axioms quote_arm_joint
end S6.ScanLine
