import S6.TemplateLoopJoint

-- @ref LLP 0002.003.001#8-the-s6-pilot — helper-entry initialization joins the source replay to the strengthened frozen-IR proof.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option linter.unusedSimpArgs false

def templatePreparedSource (a : EntryInput) (heap : State) (start limit scratch : Nat) : Surface.Context :=
  (sourceFrameContext ((templateEntry a heap start limit scratch).set "frames" (Val.nat .size 1)) a scratch 0).set "i" (Val.nat .size (start+1))

def templateSourceInit : List Surface.Stmt := [
  .binding true "frames" (some (.int .size)) (.num .size 1),
  .invoke "frame" [.var "toks",.var "scratch",.num .u32 0],
  .letMut "i" (.binary .add (.var "start") (.num .size 1))]

theorem template_source_init (source : Source a c) (tokens : Tokens a c)
    (start limit scratch : Nat) (hs : start < limit) (hl : limit ≤ a.n) (hi : scratch < a.tokenCapacity) :
    TemplateReplay layouts templateProgram templateSourceInit (templateEntry a c.state start limit scratch) .normal
      (templatePreparedSource a c.state start limit scratch) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  apply TemplateReplay.binding (v := Val.nat .size 1) (PureValue.num (by decide))
  apply frame_invoke_path (index := scratch) (depth := 0)
    (indexExpr := .var "scratch") (depthExpr := .num .u32 0)
    (indexValue := PureValue.var (by rfl)) (depthValue := PureValue.num (by decide)) (buf := by rfl) (unreserved := by rfl)
    hi (token_nowrap tokens) ((tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2)
  apply TemplateReplay.letMut (v := Val.nat .size (start+1))
  · exact pure_nat_add (lhs := .var "start") (rhs := .num .size 1) (PureValue.var (by rfl)) (PureValue.num (by decide))
      (by change start < 2^64; omega) (by decide) (by change start+1 ≤ 9007199254740991; omega)
  · exact TemplateReplay.nil

theorem template_prepared_bindings (a : EntryInput) (heap : State) (start limit scratch : Nat) :
    TemplateBindings a (templatePreparedSource a heap start limit scratch) start limit scratch 1 (start+1) := by
  constructor <;> rfl

theorem template_prepared_full (a : EntryInput) (heap : State) (start limit scratch slots : Nat)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (cap : scratch+slots ≤ a.tokenCapacity) (positive : 0 < slots) :
    FullFrames a heap scratch slots (templatePreparedSource a heap start limit scratch).heap (setDepth noDepths 0 0) := by
  let ctx := (templateEntry a heap start limit scratch).set "frames" (Val.nat .size 1)
  have full : FullFrames a heap scratch slots ctx.heap noDepths := full_frames_transport full_frames_initial rfl rfl
  exact source_frame_full (ctx := ctx) (j := 0) full nowrap cap positive

theorem template_full_ir_source_joint (a : EntryInput) (c : Config) (start limit committed scratch slots : Nat)
    (ready : FrameReady LaserFragment.fn_947 c) (source : Source a c) (tokens : Tokens a c)
    (hstart : start < limit) (hlimit : limit ≤ a.n)
    (tailRoom : TemplateTail a committed scratch slots) (room : limit-start ≤ slots)
    (prefixTokens : TokenPrefix a c committed)
    (inputs : Inputs c (templateParamEnv start limit scratch)) :
    ∃ result last final, Checked lexerS3 a LaserFragment.fn_947.body c .returned (optionSizeValues result) last ∧
      TemplateCompletion layouts templateProgram templateEnd.body (templateEntry a c.state start limit scratch) (.returned (.optionSize result)) final ∧
      (∃ model, FullTemplateRelation a c scratch (limit-start) last.frame last.state model) ∧
      last.state.mem = final.heap.mem ∧ last.state.initialized = final.heap.initialized := by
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
  obtain ⟨middle,init,hframe,rel1,agree1,_⟩ := template_exec_sound_full (c := initBase) (env := (templateParamEnv start limit scratch,noDepths))
    source tokens live smallTail prefixTokens hlimit ready.2.2.1 ready.2.2.2.1 ⟨template_relation_refl a c scratch (limit-start),full_frames_initial⟩ rfl
    (agrees_of_inputs inputs) initExec
  have hf1 : middle.frame = c.frame := hframe
  have hc1 : middle.callers = c.callers := checked_callers (c := initBase) init
  have initInputs : Inputs middle (templateInitEnv start limit scratch) := fun pair hp => agree1 _ _ (initKnown pair hp)
  let prepBase := {middle with todo := .stmt (.seq templateCursorAssignCode (.seq templateLoopCode templateAfterCode)) :: c.todo}
  obtain ⟨prepEnv,prepExec,prepKnown⟩ := template_cursor_prep_exec a c.state.mem start limit scratch (limit-start)
    (setDepth noDepths 0 0) source.1.1.1 hstart hlimit
  obtain ⟨prepared,prep,hframe2,rel2,agree2,_⟩ := template_exec_sound_full (c := prepBase) (env := (templateInitEnv start limit scratch,setDepth noDepths 0 0))
    source tokens live smallTail prefixTokens hlimit (by change middle.frame.bindings.map (·.decl) = _; rw [hf1]; exact ready.2.2.1)
    (by change CellDistinct middle.frame; rw [hf1]; exact ready.2.2.2.1) rel1 hc1
    (agrees_of_inputs initInputs) prepExec
  have hf2 : prepared.frame = c.frame := hframe2.trans hf1
  have hc2 : prepared.callers = c.callers := (checked_callers (c := prepBase) prep).trans hc1
  have prepInputs : Inputs prepared (templatePreparedEnv start limit scratch) := fun pair hp => agree2 _ _ (prepKnown pair hp)
  let assignBase := {prepared with todo := .stmt (.seq templateLoopCode templateAfterCode) :: c.todo}
  obtain ⟨assignEnv,assignExec,assignKnown⟩ := template_cursor_assign_exec a c.state.mem start limit scratch (limit-start) (setDepth noDepths 0 0)
  obtain ⟨assigned,assign,hframe3,rel3,agree3,_⟩ := template_exec_sound_full (c := assignBase) (env := (templatePreparedEnv start limit scratch,setDepth noDepths 0 0))
    source tokens live smallTail prefixTokens hlimit (by change prepared.frame.bindings.map (·.decl) = _; rw [hf2]; exact ready.2.2.1)
    (by change CellDistinct prepared.frame; rw [hf2]; exact ready.2.2.2.1) rel2 hc2
    (agrees_of_inputs prepInputs) assignExec
  have hf3 : assigned.frame = c.frame := hframe3.trans hf2
  have hc3 : assigned.callers = c.callers := (checked_callers (c := assignBase) assign).trans hc2
  let loopBase := {assigned with todo := c.todo}
  have loopFacts : FullTemplateState a c start limit scratch (limit-start) loopBase (start+1) 1 (setDepth noDepths 0 0) :=
    ⟨by change assigned.frame.bindings.map (·.decl) = _; rw [hf3]; exact ready.2.2.1,
      by change CellDistinct assigned.frame; rw [hf3]; exact ready.2.2.2.1,
      rel3,hc3,template_known_inputs agree3 assignKnown,template_model_initial hstart⟩
  have sourceFull := template_prepared_full a c.state start limit scratch (limit-start) (token_nowrap tokens) smallTail.2.1 (by omega)
  have equal := full_frames_unique sourceFull rel3.2
  have sourceHeader : TemplateSourceHeader a loopBase (templatePreparedSource a c.state start limit scratch) start limit scratch 1 (start+1) :=
    (template_prepared_bindings a c.state start limit scratch).header equal.1 equal.2
  obtain ⟨result,last,final,loop,sourceLoop,relLast,mem,initialized⟩ := template_loop_and_after_joint source tokens live smallTail prefixTokens
    (Nat.le_refl _) hlimit loopBase _ loopFacts sourceHeader
  have body : Checked lexerS3 a LaserFragment.fn_947.body c .returned (optionSizeValues result) last := by
    rw [template_code]
    exact checked_seq init (checked_seq prep (checked_seq assign loop))
  refine ⟨result,last,final,body,?_,relLast,mem,initialized⟩
  exact TemplateReplay.prepend_completion (template_source_init source tokens start limit scratch hstart hlimit
    (by have cap := smallTail.2.1; omega)) sourceLoop

#print axioms template_full_ir_source_joint
end S6.Pilot
