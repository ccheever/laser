import S4Shape.V2.Prep.RootCallUniqueness
import S4Shape.V2.Prep.RootTrimCheckpoint

-- @ref LLP 0002.003#118-s4-the-route — every trim in an isolated physical-line front equals its constructed S3 checkpoint, including arbitrarily many search-loop iterations.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootPhysical Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

 def rootTrimTarget : Stmt → Bool
   | .call _ "trimmed_end" _ _ => true
   | _ => false

 def rootTrimFuture (sig : CallSignature) : Bool := !(sig.name == "trimmed_end")

 def rootLocalSentinel : List Task :=
   [.loopNext .skip (.lit (.bool false)) RootSplit.annotation .skip [],.stmt (.ret [])]

 theorem root_trim_local_certificate :
     RootFlowCallTails rootTrimTarget rootTrimFuture
       ([.stmt (RootSplit.left RootSplit.body)] ++ rootLocalSentinel) := by
   unfold RootFlowCallTails FlowTasks
   repeat' constructor
   all_goals decide +kernel

 theorem root_trim_local_checkpoint
     (ready : Ready a s count [] origin) (line : s.line ≤ s.base) (inside : s.base < a.n) :
     ∃ p n physical, Steps lexerS3 n {origin with todo := [.stmt (RootSplit.left RootSplit.body)]} p ∧
       p.frame = origin.frame ∧ p.callers = [] ∧
       (∃ rest, p.todo = .stmt trimCall :: rest) ∧
       p.frame.read p.state "$callArgument67" = .ok (u64 s.base) ∧
       p.frame.read p.state "$callArgument68" = .ok (u64 physical) ∧ s.base ≤ physical ∧ physical ≤ a.n := by
  let c := {origin with todo := [.stmt (RootSplit.left RootSplit.body)]}
  have pending : c.todo = .stmt (RootSplit.left RootSplit.body) :: [] := rfl
  let tail : List Task := []
  let remaining : Stmt := .seq trimPosition routeTail
  let base := {c with todo := .stmt remaining :: tail}
  let rest0 : Stmt := .seq (.seq physicalLoop nextSetup) callSetup
  obtain ⟨m,lineRun,mReady⟩ := line_initialization a s count line inside
    {base with todo := .stmt rest0 :: base.todo} (ready_stable origin _ ready)
  obtain ⟨p,physicalRun,physical,lower,upper,advance,pReady⟩ := physical_stage a (raised s) count inside
    {m with todo := .stmt nextSetup :: .stmt callSetup :: base.todo} (ready_stable _ _ mReady)
  obtain ⟨q,nextRun,qReady⟩ := next_setup a (raised s) count physical upper
    {p with todo := .stmt callSetup :: base.todo} (ready_stable _ _ pReady)
  obtain ⟨t,callRun,tReady⟩ := call_setup a (raised s) count physical
    {q with todo := base.todo} (ready_stable _ _ qReady)
  have run : SegmentRun a firstHalf base .normal t := lineRun.seq ((physicalRun.seq nextRun).seq callRun)
  have cShape : c.todo = .stmt (.seq firstHalf remaining) :: tail := by
    simpa only [physical_front_shape] using pending
  have first := source_seq_step cShape
  have tTodo : t.todo = .stmt remaining :: tail := by cases run.checked.segment; assumption
  have second := source_seq_step tTodo
  have third := source_seq_step (c := {t with todo := .stmt trimPosition :: .stmt routeTail :: tail}) rfl
  have fourth := source_seq_step (c := {t with todo := .stmt (.seq trimCall endSetup) :: .stmt posSetup :: .stmt routeTail :: tail}) rfl
  let target := {t with todo := .stmt trimCall :: .stmt endSetup :: .stmt posSetup :: .stmt routeTail :: tail}
  have path := (Steps.single first).trans (run.checked.segment.path.trans
    ((Steps.single second).trans ((Steps.single third).trans (Steps.single fourth))))
  have frame : target.frame = c.frame := run.frame
  refine ⟨target,_,physical,path,frame,tReady.1.2.2.1,⟨_,rfl⟩,?_,?_,lower,upper⟩
  · exact tReady.2 ("$callArgument67",u64 s.base) (by simp [raised])
  · exact tReady.2 ("$callArgument68",u64 physical) (by simp)

 theorem root_trim_local_arguments
     (ready : Ready a s count [] origin) (line : s.line ≤ s.base) (inside : s.base < a.n)
     (old : OldActivation lexerS3 origin.frame limit) (bound : limit ≤ origin.state.nextCell)
     (reached : Steps lexerS3 steps {origin with todo := [.stmt (RootSplit.left RootSplit.body)]} c)
     (same : c.frame = origin.frame) (callers : c.callers = [])
     (pending : c.todo = .stmt (.call dst "trimmed_end" args site) :: rest) :
     ∃ physical tail, c.todo = .stmt trimCall :: tail ∧
       c.frame.read c.state "$callArgument67" = .ok (u64 s.base) ∧
       c.frame.read c.state "$callArgument68" = .ok (u64 physical) ∧ s.base ≤ physical ∧ physical ≤ a.n := by
   obtain ⟨p,n,physical,path,frame,scope,⟨tail,call⟩,read0,read1,lower,upper⟩ :=
     root_trim_local_checkpoint ready line inside
   have equal := root_local_call_unique
     (initial := {origin with todo := [.stmt (RootSplit.left RootSplit.body)]})
     (target := rootTrimTarget) (future := rootTrimFuture)
     (sentinel := rootLocalSentinel) old bound ready.1.2.2.1
     root_trim_local_certificate reached path same frame callers scope pending
     (show p.todo = .stmt (.call ["$callResult69"] "trimmed_end"
       [.buffer "b",.value (.local "$callArgument67"),.value (.local "$callArgument68")]
       ⟨"lexer.lsr",215,15,[]⟩) :: tail from call)
     (by rfl) (by rfl) (by rfl) (by rfl)
   subst c
   exact ⟨physical,tail,call,read0,read1,lower,upper⟩

#print axioms root_trim_local_checkpoint
#print axioms root_trim_local_arguments
end S4Shape.Callee
