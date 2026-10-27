import S6.Helpers.ScopeTemplateLoopJoint
import S6.Helpers.Traps

-- @ref LLP 0002.003.001#8-the-s6-pilot — initialize the actual source Scope before replaying the finite checked template history.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem machine_read_no_loan (read : machineRead ctx loans name = .ok value) : loans.contains name = false := by
  unfold machineRead at read
  split at read
  · cases read
  · rename_i clear; exact Bool.eq_false_iff.mpr clear

theorem template_entry_clear (input : Joint.Entry.template_end a c entry) : ClearLoans entry.loans := by
  obtain ⟨start,limit,committed,scratch,slots,source,tokens,hs,hl,hpad,tail,room,prefixTokens,inputs,
    bufRead,tokRead,startRead,limitRead,scratchRead,unreserved,available,mem,init⟩ := input
  constructor
  intro name member
  simp only [loanNames,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact machine_read_no_loan bufRead
  · exact machine_read_no_loan tokRead
  · exact machine_read_no_loan startRead
  · exact machine_read_no_loan limitRead
  · exact machine_read_no_loan scratchRead
  all_goals exact available _ (by decide)

structure TemplateEntryData (a : EntryInput) (ctx : Surface.Context) (start limit scratch : Nat) : Prop where
  startRead : ctx.read "start" = .ok (Val.nat .size start)
  limitRead : ctx.read "limit" = .ok (Val.nat .size limit)
  scratchRead : ctx.read "scratch" = .ok (Val.nat .size scratch)
  source : ctx.buffer "b" = .ok (sourceBuffer a)
  tokens : ctx.buffer "toks" = .ok (tokenBuffer a)
  unreserved : ReservationsSafe ctx

def preparedContext (ctx : Surface.Context) (a : EntryInput) (start scratch : Nat) : Surface.Context :=
  (sourceFrameContext (ctx.set "frames" (Val.nat .size 1)) a scratch 0).set "i" (Val.nat .size (start+1))

variable {a : EntryInput} {ctx : Surface.Context} {start limit scratch slots : Nat} {ir : State}

theorem prepared_bindings (data : TemplateEntryData a ctx start limit scratch) :
    TemplateBindings a (preparedContext ctx a start scratch) start limit scratch 1 (start+1) := by
  constructor
  · simpa only [preparedContext,sourceFrameContext,read_heap,
      read_set_other _ "i" "start" _ (by decide),read_set_other _ "frames" "start" _ (by decide)] using data.startRead
  · simpa only [preparedContext,sourceFrameContext,read_heap,
      read_set_other _ "i" "limit" _ (by decide),read_set_other _ "frames" "limit" _ (by decide)] using data.limitRead
  · simpa only [preparedContext,sourceFrameContext,read_heap,
      read_set_other _ "i" "scratch" _ (by decide),read_set_other _ "frames" "scratch" _ (by decide)] using data.scratchRead
  · change ((ctx.set "frames" (Val.nat .size 1)).set "i" (Val.nat .size (start+1))).read "frames" = _
    rw [read_set_other _ "i" "frames" _ (by decide)]
    exact read_set_scalar _ _ _ _
  · exact read_set_scalar _ _ _ _
  · simpa only [preparedContext,sourceFrameContext,Surface.Context.buffer,read_heap,
      read_set_other _ "i" "b" _ (by decide),read_set_other _ "frames" "b" _ (by decide)] using data.source
  · simpa only [preparedContext,sourceFrameContext,Surface.Context.buffer,read_heap,
      read_set_other _ "i" "toks" _ (by decide),read_set_other _ "frames" "toks" _ (by decide)] using data.tokens
  · exact data.unreserved

theorem prepared_full (data : TemplateEntryData a ctx start limit scratch)
    (mem : ir.mem = ctx.heap.mem) (init : ir.initialized = ctx.heap.initialized)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (cap : scratch+slots ≤ a.tokenCapacity) (positive : 0 < slots) :
    FullFrames a ir scratch slots (preparedContext ctx a start scratch).heap (setDepth noDepths 0 0) := by
  have initial : FullFrames a ir scratch slots (ctx.set "frames" (Val.nat .size 1)).heap noDepths :=
    full_frames_transport full_frames_initial mem.symm init.symm
  exact source_frame_full (ctx := ctx.set "frames" (Val.nat .size 1)) (j := 0) initial nowrap cap positive

theorem template_initial_path {loans : List String} [ClearLoans loans]
    (entry : Scope) (sameLoans : entry.loans = loans) (data : TemplateEntryData a entry.context start limit scratch)
    (hn : a.n ≤ 16777214) (hs : start < limit) (hl : limit ≤ a.n) (hi : scratch < a.tokenCapacity)
    (nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (align : a.tokens.toNat % 4 = 0)
    (tail : TemplateCompletion (loans := loans) layouts templateProgram
      [sourceTemplateLoop,.result .noneSize] (preparedContext entry.context a start scratch) flow final) :
    ∃ finalReadonly, BodyPath layouts templateProgram templateEnd.body entry flow ⟨final,loans,finalReadonly⟩ := by
  subst loans
  let initial := entry.context.set "frames" (Val.nat .size 1)
  let stored := sourceFrameContext initial a scratch 0
  let readonly := (entry.readonly.filter (· != "frames")).filter (· != "i")
  have safe : TemplateWritable readonly := by simp [readonly,TemplateWritable]
  obtain ⟨finalReadonly,_,path⟩ := tail readonly safe
  refine ⟨finalReadonly,?_⟩
  change BodyPath layouts templateProgram (.binding true "frames" (some (.int .size)) (.num .size 1) :: _) _ _ _
  apply BodyPath.binding (v := Val.nat .size 1) (ExprPath.num (by decide))
  have call := frame_call_path (loans := entry.loans) (ctx := initial) (.var "scratch") (.num .u32 0) scratch 0
    (PureValue.var (loans := entry.loans) (read_reserve_scalar initial "scratch" _
      ((read_set_other _ "frames" "scratch" _ (by decide)).trans data.scratchRead)))
    (PureValue.num (loans := entry.loans) (by decide))
    (by simpa only [initial,Surface.Context.buffer,read_set_other _ "frames" "toks" _ (by decide)] using buffer_read data.tokens)
    data.unreserved hi nowrap align (entry.readonly.filter (· != "frames"))
  apply BodyPath.invoke call
  apply BodyPath.letMut (v := Val.nat .size (start+1))
  · have read : machineRead stored entry.loans "start" = .ok (Val.nat .size start) := by
      simp only [machineRead,LoanFree.clear (loans := entry.loans) (name := "start"),Bool.false_eq_true,↓reduceIte]
      simpa only [stored,initial,sourceFrameContext,read_heap,read_set_other _ "frames" "start" _ (by decide)] using data.startRead
    exact ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (by decide)) rfl rfl
      (by change start < 2^64; omega) (by decide) (by simp [IntTy.max,show start+1 ≤ 9007199254740991 by omega])
  · exact path

theorem template_scope_joint (a : EntryInput) (c : Config) (entry : Scope)
    (start limit committed scratch slots : Nat) [ClearLoans entry.loans]
    (data : TemplateEntryData a entry.context start limit scratch)
    (memory : c.state.mem = entry.context.heap.mem) (initialization : c.state.initialized = entry.context.heap.initialized)
    (ready : FrameReady LaserFragment.fn_947 c) (source : Source a c) (tokens : Tokens a c)
    (hstart : start < limit) (hlimit : limit ≤ a.n)
    (tailRoom : TemplateTail a committed scratch slots) (room : limit-start ≤ slots)
    (prefixTokens : TokenPrefix a c committed) (inputs : Inputs c (templateParamEnv start limit scratch)) :
    ∃ result last final, Checked lexerS3 a LaserFragment.fn_947.body c .returned (optionSizeValues result) last ∧
      BodyPath layouts templateProgram templateEnd.body entry (.returned (.optionSize result)) final ∧
      last.frame = c.frame ∧ last.state.mem = final.context.heap.mem ∧ last.state.initialized = final.context.heap.initialized := by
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
  have sourceFull := prepared_full data memory initialization (slots := limit-start) (token_nowrap tokens) smallTail.2.1 (by omega)
  have equal := full_frames_unique sourceFull rel3.2
  have sourceHeader : TemplateSourceHeader a loopBase (preparedContext entry.context a start scratch) start limit scratch 1 (start+1) :=
    (prepared_bindings data).header equal.1 equal.2
  obtain ⟨result,last,final,loop,sourceLoop,relLast,mem,initialized⟩ := template_loop_and_after_joint
    (loans := entry.loans) source tokens live smallTail prefixTokens (Nat.le_refl _) hlimit loopBase _ loopFacts sourceHeader
  have body : Checked lexerS3 a LaserFragment.fn_947.body c .returned (optionSizeValues result) last := by
    rw [template_code]
    exact checked_seq init (checked_seq prep (checked_seq assign loop))
  obtain ⟨finalReadonly,path⟩ := template_initial_path (loans := entry.loans) entry rfl data source.1.1.1 hstart hlimit
    (by have cap := smallTail.2.1; omega) (token_nowrap tokens)
    ((tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2) sourceLoop
  exact ⟨result,last,⟨final,entry.loans,finalReadonly⟩,body,path,((Classical.choose_spec relLast).1.1),mem,initialized⟩

#print axioms machine_read_no_loan
#print axioms template_entry_clear
#print axioms prepared_bindings
#print axioms prepared_full
#print axioms template_initial_path
#print axioms template_scope_joint
end S6.Pilot.ScopeTemplate

namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Hoare

theorem template_end_normal : Joint.Normal LaserFragment.fn_947 templateEnd Joint.Entry.template_end := by
  intro a c entry ready contract
  have clear := ScopeTemplate.template_entry_clear contract
  letI : ScopeTemplate.ClearLoans entry.loans := clear
  obtain ⟨start,limit,committed,scratch,slots,source,tokens,hs,hl,hpad,tail,room,prefixTokens,inputs,
    bufRead,tokRead,startRead,limitRead,scratchRead,unreserved,available,mem,init⟩ := contract
  let data : ScopeTemplate.TemplateEntryData a entry.context start limit scratch :=
    ⟨context_read_of_machine_read startRead,context_read_of_machine_read limitRead,context_read_of_machine_read scratchRead,
      buffer_of_machine_read bufRead,buffer_of_machine_read tokRead,
      unreserved,read_buffer_permission (context_read_of_machine_read bufRead)⟩
  obtain ⟨result,last,final,checked,path,hframe,memory,initialized⟩ := ScopeTemplate.template_scope_joint a c entry
    start limit committed scratch slots data mem init ready source tokens hs hl tail room prefixTokens inputs
  refine ⟨optionSizeValues result,last,.optionSize result,final,checked,hframe,checked_callers checked,path,?_,?_,memory,initialized,?_⟩
  · simp [templateEnd]
  · cases result <;> rfl
  · simp [InoutsAgree,LaserFragment.fn_947]

theorem template_end_trap : Joint.Trap LaserFragment.fn_947 templateEnd Joint.Entry.template_end := Joint.trap_of_normal template_end_normal

#print axioms template_end_normal
#print axioms template_end_trap
end S6.Pilot
