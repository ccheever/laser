import S6.ScanLine.ArmLocals
import S6.ScanLine.TemplateCall
import S6.ScanLine.TemplateSource
import S6.ScanLine.PunctAdvance
import Validator.Showcase.LexerCore.ScanQuotedColor.TemplateCode

/-!
[inferred] The selected template arm composes its two bindings, the supplied
callee joint, Option refusal/unwrap and kind 4. Scratch writes retain complete
heap/init agreement; the exact source State record and bad_col survive.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete selected template correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Hoare.CoreRules ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem template_arm_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (state : LexState)
    (cursor finish : Nat) (live : LiveFrame scanLineFn c) (src : Source a c) (tokens : Tokens a c)
    (header : CursorScope a s cursor finish) (fields : FieldsAgree s.context state)
    (input : Inputs c (templateInput state.ntok cursor finish))
    (tokensRead : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)))
    (free : s.context.reservations.any (fun r => r.1 == "toks") = false)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : cursor < finish) (bound : finish ≤ a.n)
    (tail : TemplateTail a state.ntok state.ntok (finish-cursor)) (prefix_ : TokenPrefix a c state.ntok) :
    ∃ (tag : Bool) (t : Config) (final : Scope) (next : Nat),
      CoreRules.Checked lexerS3 a templateArm c (if tag then .normal else .returned) (if tag then [] else [u32 6]) t ∧
      Effect scanLineFn c t (TokenRange a state.ntok (finish-cursor)) ∧
      Prefix fullLayouts fullProgram template s (templateSourceFlow tag) final ∧
      SharedStateAgree scanLineFn c.frame t.state final.context ∧ FieldsAgree final.context state ∧
      CursorScope a final next finish ∧ LiveFrame scanLineFn t ∧ Source a t ∧ Tokens a t ∧ TokenPrefix a t state.ntok ∧
      cursor ≤ next ∧ next ≤ finish ∧ t.frame.read t.state "i@1393" = .ok (u64 next) ∧
      (tag = true → cursor < next ∧ t.frame.read t.state "kind@1773" = .ok (u32 4) ∧
        machineRead final.context final.loans "kind" = .ok (Val.nat .u32 4)) ∧
      ArmLocals s final ∧ t.frame.read t.state "begin@1610" = c.frame.read c.state "begin@1610" := by
  let afterBefore : Validator.Showcase.FragmentV1.Stmt := .seq (.seq templateArg Scan.templateStatement) templateCopies
  let d0 := {c with todo := .stmt afterBefore::.stmt templatePost::c.todo}
  obtain ⟨r,before,fr,er,ar⟩ := read_exec (c := d0) src (Split.live_todo live _) input template_before_run
  have lr := read_live (Split.live_todo live d0.todo) fr (quote_scope before) er
  have sr := Scan.source_of_read src fr er
  let argBase := {r with todo := .stmt Scan.templateStatement::.stmt templateCopies::.stmt templatePost::c.todo}
  have argInputs : Inputs argBase (templateBeforeEnv state.ntok cursor finish) := by
    apply inputs_of_agrees ar
    intro nv member
    simp only [templateBeforeEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨u,arg,fu,eu,au⟩ := read_exec (c := argBase) sr (Split.live_todo lr _) argInputs template_arg_run
  have prefixEffect : CoreRules.ReadEffect quoteKeep c.frame c.state u.state := er.trans (by simpa only [argBase,fr,d0] using eu)
  have frameUC : u.frame = c.frame := fu.trans fr
  have callersUC : u.callers = c.callers := (quote_scope (c := argBase) (t := u) arg).trans (quote_scope (c := d0) (t := r) before)
  have liveU := read_live live frameUC callersUC prefixEffect
  have srcU := Scan.source_of_read src frameUC prefixEffect
  have tokensU := tokens_of_same_bytes tokens frameUC prefixEffect.1.2.1 prefixEffect.1.2.2.1
  have prefixU : TokenPrefix a u state.ntok := tokenPrefix_of_same_bytes prefix_ prefixEffect.1.2.1 prefixEffect.1.2.2.1
  let scratchScope := templateScratch s state.ntok
  have scratchHeader : CursorScope a scratchScope cursor finish :=
    header.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide) (by decide)
  have scratchEffect : LocalEffect ["scratch_start"] s scratchScope := LocalEffect.bind (by simp)
  have scratchFields := fields_local fields scratchEffect (by simp)
  have scratchSource : ExprPath fullLayouts fullProgram (.field "s" "ntok") s (Val.nat .size state.ntok) s :=
    ExprPath.field (field_machine_read (Bool.or_eq_false_iff.mp header.caller.state).2 (fields "ntok" _ (by simp [stateFields])))
  have scratchRead : machineRead scratchScope.context scratchScope.loans "scratch_start" = .ok (Val.nat .size state.ntok) :=
    read_bind_scalar (header.locals "scratch_start" (by decide))
  have scratchTokens := (scratchEffect.machineRead (by simp : "toks" ∉ ["scratch_start"])).trans tokensRead
  have sharedU : SharedStateAgree scanLineFn u.frame u.state scratchScope.context := by
    rw [frameUC]
    exact shared_read_effect (scratchEffect.shared_scan (by simp) (by simp) shared)
      (restrict_read prefixEffect (fun _ member => List.mem_append_left _ member))
  let callBase := {u with todo := .stmt templateCopies::.stmt templatePost::c.todo}
  have callInputs : Inputs callBase [(Scan.templateSite.startArgument,u64 cursor),(Scan.templateSite.limitArgument,u64 finish),
      (Scan.templateSite.scratchArgument,u64 state.ntok)] := by
    apply inputs_of_agrees au
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> rfl
  obtain ⟨tag,payload,v,heap,call,callEffect,result0,result1,answer,prefixV,sourceCall,callShared,liveV,srcV,tokensV,other⟩ :=
    template_call_joint callees a callBase scratchScope cursor finish state.ntok state.ntok (finish-cursor)
      (Split.live_todo liveU _) srcU tokensU inside bound tail (Nat.le_refl _) prefixU callInputs scratchHeader scratchRead scratchTokens free sharedU
  let afterCall := withHeap scratchScope heap
  have afterHeader : CursorScope a afterCall cursor finish :=
    ⟨SourceView.of_shared srcV scratchHeader.view.read callShared.2.1,scratchHeader.cursor,scratchHeader.limit,
      scratchHeader.writeCursor,⟨scratchHeader.caller.state,scratchHeader.caller.column,scratchHeader.caller.kind⟩,scratchHeader.locals⟩
  let boundScope := templateBound afterCall tag payload
  have boundHeader : CursorScope a boundScope cursor finish :=
    afterHeader.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide) (by decide)
  have optionRead := template_bound_read (tag := tag) (payload := payload) (afterHeader.locals "template" (by decide))
  have sourceTail := template_tail_source boundHeader optionRead
  have boundFields : FieldsAgree boundScope.context state :=
    fields_local (fields_with_heap scratchFields) (LocalEffect.bind (by simp : "template" ∈ ["template"])) (by simp)
  have finalFields := fields_local boundFields (template_tail_effect (tag := tag) (payload := payload)) (by simp)
  let final := templateTailScope boundScope tag payload
  let copiesBase := {v with todo := .stmt templatePost::c.todo}
  have resultInputs : Inputs copiesBase (templateResultEnv tag payload cursor finish) := by
    intro nv member
    simp only [templateResultEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact result0
    · exact result1
    · exact (other "i@1393" (by decide) (by decide)).trans (au _ _ rfl)
    · exact (other "end@1289" (by decide) (by decide)).trans (au _ _ rfl)
  obtain ⟨w,copies,fw,ew,aw⟩ := read_exec (c := copiesBase) srcV (Split.live_todo liveV _) resultInputs template_copies_run
  have liveW := read_live (Split.live_todo liveV copiesBase.todo) fw (quote_scope copies) ew
  have srcW := Scan.source_of_read srcV fw ew
  let postBase := {w with todo := c.todo}
  have postInputs : Inputs postBase (templateCopiesEnv tag payload cursor finish) := by
    apply inputs_of_agrees aw
    intro nv member
    simp only [templateCopiesEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨t,post,ft,et,ap⟩ := read_exec (c := postBase) srcW (Split.live_todo liveW _) postInputs (template_post_run tag)
  have frameTV : t.frame = v.frame := ft.trans fw
  have afterRead : CoreRules.ReadEffect quoteKeep v.frame v.state t.state := ew.trans (by simpa only [postBase,fw,copiesBase] using et)
  have afterCallers : t.callers = v.callers :=
    (quote_scope (c := postBase) (t := t) post).trans (quote_scope (c := copiesBase) (t := w) copies)
  have liveT := read_live liveV frameTV afterCallers afterRead
  have srcT := Scan.source_of_read srcV frameTV afterRead
  have tokensT := tokens_of_same_bytes tokensV frameTV afterRead.1.2.1 afterRead.1.2.2.1
  have prefixT := tokenPrefix_of_same_bytes prefixV afterRead.1.2.1 afterRead.1.2.2.1
  have argCall : CoreRules.Checked lexerS3 a (.seq templateArg Scan.templateStatement)
      {r with todo := .stmt templateCopies::.stmt templatePost::c.todo} .normal [] v := CoreRules.checked_seq arg call
  have setup : CoreRules.Checked lexerS3 a (.seq templateBefore afterBefore) {c with todo := .stmt templatePost::c.todo} .normal [] w :=
    CoreRules.checked_seq before (CoreRules.checked_seq argCall copies)
  have whole : CoreRules.Checked lexerS3 a templateArm c (if tag then .normal else .returned) (if tag then [] else [u32 6]) t := by
    cases tag <;> rw [template_arm_shape] <;> exact CoreRules.checked_seq setup post
  have preEffect : Effect scanLineFn c u (fun _ => False) := effect_of_read live frameUC callersUC
    (ScanSplit.Quoted.read_restrict prefixEffect (by intro name member; rw [Scan.scan_readonly] at member; exact List.mem_append_left _ member))
  have postEffect : Effect scanLineFn v t (fun _ => False) := effect_of_read liveV frameTV afterCallers
    (ScanSplit.Quoted.read_restrict afterRead (by intro name member; rw [Scan.scan_readonly] at member; exact List.mem_append_left _ member))
  have effect : Effect scanLineFn c t (TokenRange a state.ntok (finish-cursor)) :=
    (preEffect.weaken (by intro _ impossible; cases impossible)).trans
      (callEffect.trans (postEffect.weaken (by intro _ impossible; cases impossible)))
  have source : Prefix fullLayouts fullProgram template s (templateSourceFlow tag) final := by
    rw [template_source_shape]
    exact Prefix.binding scratchSource (Prefix.binding sourceCall sourceTail)
  have nextBounds : cursor ≤ (if tag then payload else cursor) ∧ (if tag then payload else cursor) ≤ finish ∧
      (tag = true → cursor < (if tag then payload else cursor)) := by
    cases tag
    · simp only [Bool.false_eq_true,↓reduceIte]
      exact ⟨Nat.le_refl _,by omega,by intro bad; cases bad⟩
    · simp only [↓reduceIte]
      rcases answer with ⟨bad,_⟩ | ⟨_,lower,upper⟩
      · cases bad
      · exact ⟨by omega,upper,fun _ => lower⟩
  have sourceShared : SharedStateAgree scanLineFn c.frame t.state final.context := by
    have localShared : SharedStateAgree scanLineFn callBase.frame v.state final.context :=
      (template_tail_effect (tag := tag) (payload := payload)).shared_scan (by simp) (by simp)
        (shared_set_local callShared (by decide) (by decide))
    have actual : SharedStateAgree scanLineFn v.frame v.state final.context := by rw [callEffect.1]; exact localShared
    have afterShared := shared_read_effect actual (restrict_read afterRead (fun _ member => List.mem_append_left _ member))
    simpa only [callEffect.1,callBase,frameUC] using afterShared
  refine ⟨tag,t,final,if tag then payload else cursor,whole,effect,source,sourceShared,finalFields,
    template_tail_header boundHeader,liveT,srcT,tokensT,prefixT,nextBounds.1,nextBounds.2.1,?_,?_,?_,?_⟩
  · exact ap _ _ (by cases tag <;> rfl)
  · intro yes
    subst tag
    exact ⟨nextBounds.2.2 rfl,ap _ _ rfl,read_put_scalar (Bool.or_eq_false_iff.mp boundHeader.caller.kind).2⟩

  · exact (ArmLocals.of_effect scratchEffect (by simp) (by simp) (by simp)).trans
      (ArmLocals.with_heap.trans ((ArmLocals.of_effect
        (show LocalEffect ["template"] afterCall boundScope from LocalEffect.bind (by simp)) (by simp) (by simp) (by simp)).trans
          (ArmLocals.of_effect (template_tail_effect (tag := tag) (payload := payload)) (by simp) (by simp) (by simp))))
  · have afterBegin : v.frame.read t.state "begin@1610" = v.frame.read v.state "begin@1610" :=
      afterRead.1.2.2.2.2.2 "begin@1610" (by simp [quoteKeep])
    rw [frameTV,afterBegin]
    exact (other "begin@1610" (by decide) (by decide)).trans (by rw [frameUC]; exact prefixEffect.1.2.2.2.2.2 "begin@1610" (by simp [quoteKeep]))

#print axioms template_arm_joint
end S6.ScanLine
