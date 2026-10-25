import Validator.Showcase.LexerLeaf.Scanners.TemplateLoop
import Validator.Showcase.LexerLeaf.Scanners.TemplateInit

/-!
[inferred] The exact frozen template contract follows from initialized scratch frames and checked loop progress.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — universal template helper summary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false

 theorem template_end (a : EntryInput) : template_end_contract a := by
  intro before start limit committed scratch slots fn hfn
  have lookup : lexerS3.function "template_end" = .ok LaserFragment.fn_947 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,source,tokens,hstart,hlimit,_,tailRoom,room,prefixTokens,inputs⟩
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
  have effect : Effect LaserFragment.fn_947 c last (TokenRange a scratch (limit-start)) := by
    apply effect_of_alloc ready relLast.1 (checked_callers body)
    exact relLast.2.1
  exact ⟨.returned,vs,last,body,hreturn,effect,
    tokenPrefix_tail_preserved tokens prefixTokens smallTail relLast.2.1.bytes,
    fun i hi initialized => relLast.2.1.bytes.2.1 _ initialized⟩

#print axioms template_end
end Validator.Showcase.FragmentV1.Lexer.Scanners
