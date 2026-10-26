import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.ResourceRows
import Validator.Showcase.LexerCore.RootPhysical.Front

-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen physical-line search and argument setup to construct trimmed_end's original admission before calling any endpoint helper.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootPhysical Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {s : LexState} {count : Nat}

 theorem root_trim_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (ready : Ready a s count [] c) (line : s.line ≤ s.base) (inside : s.base < a.n)
    (pending : c.todo = .stmt (RootSplit.left RootSplit.body) :: tail) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ Source a p ∧ LiveFrame LaserFragment.fn_935 p ∧
      SizeSiteFacts .trim LaserFragment.fn_935 [] a entry p := by
  let remaining : Stmt := .seq trimPosition routeTail
  let base := {c with todo := .stmt remaining :: tail}
  let rest0 : Stmt := .seq (.seq physicalLoop nextSetup) callSetup
  obtain ⟨m,lineRun,mReady⟩ := line_initialization a s count line inside
    {base with todo := .stmt rest0 :: base.todo} (ready_stable c _ ready)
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
  have policy := root_source_policy pre (reached.trans path) (frame.trans same)
  refine ⟨target,_,path,frame,root_source tReady.1.1,Split.live_todo tReady.1.2.1 target.todo,?_⟩
  apply sizeSiteFacts_of_arguments .trim policy
  refine ⟨"$callArgument67","$callArgument68","$callResult69",⟨"lexer.lsr",215,15,[]⟩,_,s.base,physical,rfl,?_,?_,lower,upper⟩
  · exact tReady.2 ("$callArgument67",u64 s.base) (by simp [raised])
  · exact tReady.2 ("$callArgument68",u64 physical) (by simp)

#print axioms root_trim_checkpoint
end S4Shape.Callee
