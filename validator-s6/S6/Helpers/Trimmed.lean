import S6.Helpers.TrimmedLoopJoint
import S6.Helpers.Template

-- @ref LLP 0002.003.001#8-the-s6-pilot — the backward UTF-8 helper completes at the actual source Scope and IR callers.
namespace S6.Pilot.TrimmedScope
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Hoare Hoare.Symbolic
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem entry_clear (contract : Joint.Entry.trimmed_end a c entry) : ClearLoans entry.loans := by
  obtain ⟨begin,finish,_,_,_,_,buf,first,last,available,_⟩ := contract
  constructor
  intro name member
  simp only [names,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact ScopeTemplate.machine_read_no_loan buf
  · exact ScopeTemplate.machine_read_no_loan first
  · exact ScopeTemplate.machine_read_no_loan last
  all_goals exact available _ (by decide)

theorem scope_joint (a : EntryInput) (c : Config) (entry : Scope)
    (ready : FrameReady LaserFragment.fn_950 c) (contract : Joint.Entry.trimmed_end a c entry) :
    ∃ result last final, Checked lexerS3 a LaserFragment.fn_950.body c .returned [u64 result] last ∧
      last.frame = c.frame ∧ BodyPath fullLayouts fullProgram trimmedEnd.body entry
        (.returned (Val.nat .size result)) final ∧
      last.state.mem = final.context.heap.mem ∧ last.state.initialized = final.context.heap.initialized := by
  letI := entry_clear contract
  obtain ⟨begin,finish,source,hbegin,hlimit,inputs,bufRead,beginRead,finishRead,available,mem,init⟩ := contract
  have hn : a.n ≤ 16777214 := source.1.1.1
  let loop := Stmt.while trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body
  let initBase := {c with todo := .stmt (.seq loop trimmedParts.after) :: c.todo}
  obtain ⟨middle,hinit,hframe,heffect,hagree,_⟩ := trimmed_exec_sound initBase ready.2.2.1 ready.2.2.2.1 source
    (agrees_of_inputs inputs) (trimmed_init_exec a c.state.mem begin finish)
  have middleFacts : TrimmedFrame a begin finish middle finish := by
    refine ⟨source_of_read source hframe heffect,?_,?_,?_⟩
    · simpa only [hframe] using ready.2.2.1
    · simpa only [CellDistinct,hframe,initBase] using ready.2.2.2.1
    · intro pair hp
      simp only [trimmedEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
      rcases hp with rfl | rfl | rfl <;> exact hagree _ _ rfl
  let ctx := entry.context.set "end" (Val.nat .size finish)
  let initialReadonly := entry.readonly.filter (· != "end")
  have bindings : Bindings a ctx begin finish finish := by
    refine ⟨?_,?_,read_set_scalar _ _ _ _,?_⟩
    · exact (read_set_other _ _ _ _ (by decide)).trans (context_read_of_machine_read beginRead)
    · exact (read_set_other _ _ _ _ (by decide)).trans (context_read_of_machine_read finishRead)
    · simpa only [ctx,Surface.Context.buffer,read_set_other _ _ _ _ (by decide : "b" ≠ "end")] using buffer_of_machine_read bufRead
  have header : Header a middle ctx begin finish finish :=
    ⟨middleFacts.1,bindings,mem.symm.trans heffect.1.2.1.symm,init.symm.trans heffect.1.2.2.1.symm,hbegin,Nat.le_refl _,hlimit⟩
  let loopBase := {middle with todo := .stmt trimmedParts.after :: c.todo}
  let startConfig := {loopBase with todo := .loopHead trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body none :: loopBase.todo}
  obtain ⟨last,result,finalCtx,path,rest,lastFacts,finalHeader,sourceLoop⟩ := loop_header_joint (loans := entry.loans)
    loopBase.todo startConfig ctx middleFacts (header.todo_transfer _) rfl (Or.inl rfl)
  have hloop := checked_while_from_path lexerS3 a loopBase trimmedParts.cond path rest
  let final := {last with todo := .stmt trimmedParts.after :: c.todo}
  have hreturn : Checked lexerS3 a trimmedParts.after {last with todo := c.todo} .returned [u64 result] final := by
    apply checked_return
    simp only [Validator.Showcase.FragmentV1.evalList,Validator.Showcase.FragmentV1.eval,trimmed_input_cursor lastFacts.2.2.2,Bind.bind,Except.bind]
    rfl
  have hbody : Checked lexerS3 a LaserFragment.fn_950.body c .returned [u64 result] final := by
    rw [trimmed_body]
    exact checked_seq hinit (checked_seq hloop hreturn)
  have hlastFrame : last.frame = loopBase.frame := (Classical.choose_spec path).2.2.2.1
  have writable : TemplateWritable (writes := ["end"]) initialReadonly := by
    intro name member; have same : name = "end" := by simpa using member
    subst name
    simp [initialReadonly]
  obtain ⟨finalReadonly,_,run⟩ := sourceLoop initialReadonly writable [.result (.var "end")]
  have resultPath : BodyPath fullLayouts fullProgram [.result (.var "end")]
      ⟨finalCtx,entry.loans,finalReadonly⟩ (.returned (Val.nat .size result)) ⟨finalCtx,entry.loans,finalReadonly⟩ :=
    BodyPath.result (PureValue.var (layouts := fullLayouts) (p := fullProgram) finalHeader.bindings.cursor finalReadonly)
  refine ⟨result,final,⟨finalCtx,entry.loans,finalReadonly⟩,hbody,hlastFrame.trans hframe,?_,finalHeader.memory.symm,finalHeader.initialized.symm⟩
  apply BodyPath.letMut (ExprPath.var finishRead)
  change BodyPath fullLayouts fullProgram (.annotatedLoop condition [invariant] rank body :: [.result (.var "end")]) _ _ _
  apply BodyPath.annotatedLoop (fun clause member => invariant_path (loans := entry.loans) header clause member initialReadonly)
  exact run _ _ resultPath

#print axioms entry_clear
#print axioms scope_joint
end S6.Pilot.TrimmedScope

namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple Hoare

theorem trimmed_end_normal : Joint.Normal LaserFragment.fn_950 trimmedEnd Joint.Entry.trimmed_end := by
  intro a c entry ready contract
  obtain ⟨result,last,final,checked,frame,path,mem,init⟩ := TrimmedScope.scope_joint a c entry ready contract
  refine ⟨[u64 result],last,Val.nat .size result,final,checked,frame,checked_callers checked,path,?_,rfl,mem,init,?_⟩
  · simp [trimmedEnd]
  · simp [InoutsAgree,LaserFragment.fn_950]

theorem trimmed_end_trap : Joint.Trap LaserFragment.fn_950 trimmedEnd Joint.Entry.trimmed_end := Joint.trap_of_normal trimmed_end_normal

#print axioms trimmed_end_normal
#print axioms trimmed_end_trap
end S6.Pilot
