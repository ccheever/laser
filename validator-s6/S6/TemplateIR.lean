import S6.SurfaceFrame
import S6.Completion
import Validator.Showcase.LexerLeaf.Scanners.TemplateEnd

/-!
[observed] Reuse the S3 initialization and whole-loop certificates without adding
any branch histories. TemplateEntryJoint supplies the stronger joint source/IR
completion proof alongside this original-summary interface.
-- @ref LLP 0002.003.001#8-the-s6-pilot — retain the original IR completion interface beside its source refinement.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def templateEntry (a : EntryInput) (heap : State) (start limit scratch : Nat) : Surface.Context :=
  ⟨[("start",Surface.Val.nat .size start),("limit",Surface.Val.nat .size limit),
    ("scratch",Surface.Val.nat .size scratch)], [sourceBuffer a,tokenBuffer a],heapView heap,[]⟩

/-- The inherited helper domain, with no source-completion premise. The exact
checked segment remains available; the frame map alone is deliberately not
presented as bytewise source refinement. -/
theorem template_ir_joint (a : EntryInput) (c : Config) (start limit committed scratch slots : Nat)
    (ready : FrameReady LaserFragment.fn_947 c) (source : Source a c) (tokens : Tokens a c)
    (hstart : start < limit) (hlimit : limit ≤ a.n)
    (tailRoom : TemplateTail a committed scratch slots) (room : limit-start ≤ slots)
    (prefixTokens : TokenPrefix a c committed)
    (inputs : Inputs c (templateParamEnv start limit scratch)) :
    ∃ vs last, Checked lexerS3 a LaserFragment.fn_947.body c .returned vs last ∧
      TemplateReturn start limit vs ∧
      ∃ model, TemplateRelation a c scratch (limit-start) last.frame last.state model := by
  have live : Live c := by
    refine ⟨fun b hb => (ready.2.2.2.2.1 b hb).1,ready.2.2.2.2.2.2.2.2.1,?_,?_⟩
    · rw [ready.1]; decide
    · intro caller hc
      exact Nat.lt_trans (by decide) (ready.2.2.2.2.2.2.2.2.2 caller hc)
  have smallTail : TemplateTail a committed scratch (limit-start) :=
    ⟨tailRoom.1,by have bound := tailRoom.2.1; omega,tailRoom.2.2⟩
  let initBase := {c with todo := .stmt (.seq templateCursorPrepCode (.seq templateCursorAssignCode (.seq templateLoopCode templateAfterCode))) :: c.todo}
  obtain ⟨initEnv,initExec,initKnown⟩ := template_init_exec a c.state.mem start limit scratch (limit-start)
    hstart (Nat.le_refl _) smallTail
  obtain ⟨middle,init,hframe,rel1,agree1,_⟩ := template_exec_sound (c := initBase) (env := (templateParamEnv start limit scratch,noDepths))
    source tokens live smallTail prefixTokens hlimit ready.2.2.1 ready.2.2.2.1 (template_relation_refl a c scratch (limit-start)) rfl
    (agrees_of_inputs inputs) initExec
  have hf1 : middle.frame = c.frame := hframe
  have hc1 : middle.callers = c.callers := checked_callers (c := initBase) init
  have initInputs : Inputs middle (templateInitEnv start limit scratch) := fun pair hp => agree1 _ _ (initKnown pair hp)
  let prepBase := {middle with todo := .stmt (.seq templateCursorAssignCode (.seq templateLoopCode templateAfterCode)) :: c.todo}
  obtain ⟨prepEnv,prepExec,prepKnown⟩ := template_cursor_prep_exec a c.state.mem start limit scratch (limit-start)
    (setDepth noDepths 0 0) source.1.1.1 hstart hlimit
  obtain ⟨prepared,prep,hframe2,rel2,agree2,_⟩ := template_exec_sound (c := prepBase) (env := (templateInitEnv start limit scratch,setDepth noDepths 0 0))
    source tokens live smallTail prefixTokens hlimit (by change middle.frame.bindings.map (·.decl) = _; rw [hf1]; exact ready.2.2.1)
    (by change CellDistinct middle.frame; rw [hf1]; exact ready.2.2.2.1) rel1 hc1
    (agrees_of_inputs initInputs) prepExec
  have hf2 : prepared.frame = c.frame := hframe2.trans hf1
  have hc2 : prepared.callers = c.callers := (checked_callers (c := prepBase) prep).trans hc1
  have prepInputs : Inputs prepared (templatePreparedEnv start limit scratch) := fun pair hp => agree2 _ _ (prepKnown pair hp)
  let assignBase := {prepared with todo := .stmt (.seq templateLoopCode templateAfterCode) :: c.todo}
  obtain ⟨assignEnv,assignExec,assignKnown⟩ := template_cursor_assign_exec a c.state.mem start limit scratch (limit-start) (setDepth noDepths 0 0)
  obtain ⟨assigned,assign,hframe3,rel3,agree3,_⟩ := template_exec_sound (c := assignBase) (env := (templatePreparedEnv start limit scratch,setDepth noDepths 0 0))
    source tokens live smallTail prefixTokens hlimit (by change prepared.frame.bindings.map (·.decl) = _; rw [hf2]; exact ready.2.2.1)
    (by change CellDistinct prepared.frame; rw [hf2]; exact ready.2.2.2.1) rel2
    hc2
    (agrees_of_inputs prepInputs) assignExec
  have hf3 : assigned.frame = c.frame := hframe3.trans hf2
  have hc3 : assigned.callers = c.callers := (checked_callers (c := assignBase) assign).trans hc2
  let loopBase := {assigned with todo := c.todo}
  have loopFacts : TemplateState a c start limit scratch (limit-start) loopBase (start+1) 1 (setDepth noDepths 0 0) :=
    ⟨by change assigned.frame.bindings.map (·.decl) = _; rw [hf3]; exact ready.2.2.1,
      by change CellDistinct assigned.frame; rw [hf3]; exact ready.2.2.2.1,
      rel3,hc3,
      template_known_inputs agree3 assignKnown,template_model_initial hstart⟩
  obtain ⟨vs,last,loop,hreturn,model,relLast⟩ := template_loop_and_after source tokens live smallTail prefixTokens (Nat.le_refl _) hlimit loopBase loopFacts
  have body : Checked lexerS3 a LaserFragment.fn_947.body c .returned vs last := by
    rw [template_code]
    exact checked_seq init (checked_seq prep (checked_seq assign loop))
  exact ⟨vs,last,body,hreturn,model,relLast⟩

/-- This closes the IR half of the requested statement on arbitrary completing
budgets. It makes no assertion that the source completes. -/
theorem template_ir_completion (a : EntryInput) (c : Config)
    (start limit committed scratch slots fuel : Nat)
    (ready : FrameReady LaserFragment.fn_947 c) (source : Source a c) (tokens : Tokens a c)
    (hstart : start < limit) (hlimit : limit ≤ a.n)
    (tailRoom : TemplateTail a committed scratch slots) (room : limit-start ≤ slots)
    (prefixTokens : TokenPrefix a c committed) (inputs : Inputs c (templateParamEnv start limit scratch))
    (callers : c.callers = []) (values : List Value)
    (normal : (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}).outcome = .returned values) :
    ∃ result last model, values = Surface.optionSizeValues result ∧
      Checked lexerS3 a LaserFragment.fn_947.body c .returned values last ∧
      TemplateRelation a c scratch (limit-start) last.frame last.state model ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}).config.state.mem = last.state.mem ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}).config.state.initialized = last.state.initialized := by
  obtain ⟨vs,last,checked,ret,model,rel⟩ := template_ir_joint a c start limit committed scratch slots
    ready source tokens hstart hlimit tailRoom room prefixTokens inputs
  obtain ⟨madeFuel,madeFinal,madeRun,madeState,_⟩ := checked_return_run lexerS3 a
    LaserFragment.fn_947.body c last vs checked callers
    (by
      rw [rel.1,ready.2.1]
      rcases ret with rfl | ⟨finish,rfl,_,_⟩ <;> exact ⟨rfl,rfl⟩)
  have actual := (completed_unique lexerS3 {c with todo := .stmt LaserFragment.fn_947.body :: c.todo}
    fuel madeFuel (by rw [normal]; intro bad; cases bad) (by rw [madeRun]; intro bad; cases bad)).trans madeRun
  have hvalues : values = vs := by
    rw [actual] at normal
    exact (Outcome.returned.inj normal).symm
  obtain ⟨result,hresult⟩ : ∃ result, values = Surface.optionSizeValues result := by
    rcases ret with rfl | ⟨finish,rfl,_,_⟩
    · exact ⟨none,hvalues⟩
    · exact ⟨some (BitVec.ofNat 64 finish),hvalues⟩
  refine ⟨result,last,model,hresult,by simpa only [hvalues] using checked,rel,?_,?_⟩
  · rw [actual]; exact congrArg State.mem madeState
  · rw [actual]; exact congrArg State.initialized madeState

#print axioms template_ir_joint
#print axioms template_ir_completion
end S6.Pilot
