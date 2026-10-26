import S4Shape.V2.Prep.RootLocalPrefix
import S4Shape.V2.Prep.RootEofDedentCheckpoint
import S4Shape.V2.Prep.RootTrimLocal
import S4Shape.V2.Prep.EpochAdmission

-- @ref LLP 0002.003#118-s4-the-route — locate the unique emit in each isolated EOF dedent body and retain its original no-allocation source prefix.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

 def rootEmitTarget : Stmt → Bool
   | .call _ "emit" _ _ => true
   | _ => false
 def rootEmitFuture (sig : CallSignature) : Bool := !(sig.name == "emit")

 theorem root_eof_body_certificate : RootFlowCallTails rootEmitTarget rootEmitFuture
     [.stmt Eof.loopBody,.stmt (.ret [])] := by
   unfold RootFlowCallTails FlowTasks
   repeat' constructor
   all_goals decide +kernel

 theorem root_eof_body_local_checkpoint
     (ready : Eof.Ready a origin s count consumed (count-i+1))
     (reads : Inputs origin (Eof.loopEnv a s count consumed i)) :
     ∃ p n, Steps lexerS3 n {origin with todo := [.stmt Eof.loopBody]} p ∧
       p.frame = origin.frame ∧ p.callers = [] ∧ p.state.nextCell = origin.state.nextCell ∧
       ∃ rest, p.todo = .stmt Eof.call :: rest := by
  let c := {origin with todo := [.stmt Eof.loopBody]}
  let tail : List Task := []
  have pending : c.todo = .stmt Eof.loopBody :: tail := rfl
  let rest1 : Stmt := .seq Eof.argCol (.seq Eof.call Eof.increment)
  let argsEnv := [("$callArgument329",u64 a.n),("$callArgument328",u64 a.n),("$callArgument327",u32 8)] ++
    Eof.loopEnv a s count consumed i
  let base := {c with todo := tail}
  obtain ⟨p,first,pReady,pEffect,pAgree,pAllocation⟩ := eof_scalar_no_allocation
    (c := {base with todo := .stmt rest1 :: tail}) (ready.todo _) reads (Eof.args_exec a s count consumed i)
    rfl rfl ready.bounded ready.credit (by
      simp [argsEnv,Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  let rest2 : Stmt := .seq Eof.call Eof.increment
  have pReads : Inputs p argsEnv := inputs_of_agrees pAgree (by
    simp [argsEnv,Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  obtain ⟨q,second,qReady,qEffect,qAgree,qAllocation⟩ := eof_scalar_no_allocation
    (c := {p with todo := .stmt rest2 :: tail}) (pReady.todo _) pReads (Eof.col_exec argsEnv)
    rfl rfl pReady.bounded pReady.credit (by
      simp [argsEnv,Eof.loopEnv,Eof.inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have arguments : Inputs q [("$callArgument327",u32 8),("$callArgument328",u64 a.n),
      ("$callArgument329",u64 a.n),("$callArgument330",u64 1)] :=
    inputs_of_agrees qAgree (by simp [argsEnv,CoreRules.Symbolic.read,Option.toExcept])
  have cShape : c.todo = .stmt (.seq Eof.args rest1) :: tail := by simpa only [Eof.body_shape] using pending
  have firstStep := source_seq_step cShape
  have pTodo : p.todo = .stmt rest1 :: tail := by cases first.segment; assumption
  have secondStep := source_seq_step pTodo
  have qTodo : q.todo = .stmt rest2 :: tail := by cases second.segment; assumption
  have thirdStep := source_seq_step qTodo
  let target := {q with todo := .stmt Eof.call :: .stmt Eof.increment :: tail}
  have path := (Steps.single firstStep).trans (first.segment.path.trans
    ((Steps.single secondStep).trans (second.segment.path.trans (Steps.single thirdStep))))
  have frame : target.frame = c.frame := qEffect.1.trans pEffect.1
  exact ⟨target,_,path,frame,qReady.current.2.2.1,qAllocation.trans pAllocation,_,rfl⟩

 theorem root_eof_body_local_epoch
     (ready : Eof.Ready a origin s count consumed (count-i+1))
     (reads : Inputs origin (Eof.loopEnv a s count consumed i))
     (old : OldActivation lexerS3 origin.frame limit) (bound : limit ≤ origin.state.nextCell)
     (reached : Steps lexerS3 steps {origin with todo := [.stmt Eof.loopBody]} c)
     (same : c.frame = origin.frame) (callers : c.callers = [])
     (pending : c.todo = .stmt (.call dst "emit" args site) :: rest) :
     c.state.nextCell = origin.state.nextCell := by
   obtain ⟨p,n,path,frame,scope,epoch,tail,call⟩ := root_eof_body_local_checkpoint ready reads
   have equal := root_local_call_unique (initial := {origin with todo := [.stmt Eof.loopBody]})
     (target := rootEmitTarget) (future := rootEmitFuture) (sentinel := [.stmt (.ret [])])
     old bound ready.current.2.2.1 root_eof_body_certificate reached path same frame callers scope pending
     (show p.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument327"),
       .value (.local "$callArgument328"),.value (.local "$callArgument329"),.value (.local "$callArgument330"),
       .inout (LexState.names "s@5117")] ⟨"lexer.lsr",323,7,[]⟩) :: tail from call)
     (by rfl) (by rfl) (by rfl) (by rfl)
   rw [equal]
   exact epoch

 theorem root_eof_body_cover
     (ready : Eof.Ready a origin s count consumed (count-i+1))
     (reads : Inputs origin (Eof.loopEnv a s count consumed i))
     (enabled : s.nref = 0) (lower : 1 ≤ i) (inside : i < count)
     (old : OldActivation lexerS3 origin.frame limit) (bound : limit ≤ origin.state.nextCell)
     (marker : Task) (tail : List Task)
     (notCall : ∀ dst name args site, marker ≠ .stmt (.call dst name args site)) :
     ∃ t n, Steps lexerS3 n {origin with todo := .stmt Eof.loopBody :: marker :: tail} t ∧
       Eof.Ready a t (Eof.emitted s 1) count consumed (count-i) ∧
       Inputs t (Eof.loopEnv a (Eof.emitted s 1) count consumed (i+1)) ∧
       t.todo = marker :: tail ∧ t.frame = origin.frame ∧
       ∀ c k, Steps lexerS3 k {origin with todo := .stmt Eof.loopBody :: marker :: tail} c → k < n →
         c.frame = origin.frame → c.callers = [] →
         ∀ dst args site rest, c.todo = .stmt (.call dst "emit" args site) :: rest →
           NoAllocationSourcePrefix {origin with todo := .stmt Eof.loopBody :: marker :: tail} c := by
   let base := {origin with todo := []}
   obtain ⟨last,checked,lastReady,effect,lastReads⟩ := Eof.body_checked a (helper_summaries a) base
     s count consumed i (ready.todo _) reads enabled lower inside
   let finish := outerSuffix (marker :: tail) last
   have todo : last.todo = [] := by cases checked.segment; assumption
   have callers : last.callers = [] := lastReady.current.2.2.1
   have path : Steps lexerS3 checked.count {origin with todo := .stmt Eof.loopBody :: marker :: tail} finish := by
     have transported := steps_outerSuffix (suffix := marker :: tail) checked.segment.path
     simpa only [finish,outerSuffix,base,ready.current.2.2.1,outerCallers,List.isEmpty_nil,ite_true,List.cons_append,List.nil_append] using transported
   refine ⟨finish,checked.count,path,?_,lastReads,?_,effect.1,?_⟩
   · simpa only [finish,outerSuffix,callers,outerCallers,List.isEmpty_nil,ite_true] using lastReady.todo (last.todo ++ marker :: tail)
   · simp only [finish,outerSuffix,callers,List.isEmpty_nil,ite_true,todo,List.nil_append]
   · intro c k reached within same scope dst args site rest pending
     obtain ⟨localC,localPath,equal⟩ := root_localize_prefix checked.segment.path
       (suffix := marker :: tail)
       (by simpa only [outerSuffix,base,ready.current.2.2.1,outerCallers,List.isEmpty_nil,ite_true,List.cons_append,List.nil_append] using reached) (by omega)
     have localScope : localC.callers = [] := root_outerSuffix_callers (equal ▸ scope)
     obtain ⟨localRest,localPending⟩ := root_outerSuffix_call (equal ▸ scope) notCall (equal ▸ pending)
     have epoch := root_eof_body_local_epoch ready reads old bound localPath
       (by simpa only [equal,outerSuffix] using same) localScope localPending
     exact ⟨k,reached,by simpa only [equal,outerSuffix] using epoch⟩

#print axioms root_eof_body_local_epoch
#print axioms root_eof_body_cover
end S4Shape.Callee
