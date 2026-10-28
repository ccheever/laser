import SInline.RootRefusalAdvance
import S4Shape.V2.RootJoint.RefusalBreakCode

-- @ref LLP 0002.003#118-s4-the-route — check both real nearest-loop breaks and their outer annotations at refusal twenty.
namespace SInline.RootRefusal.Stop
open S4Shape.V2.RootJoint.Refusal.Stop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem break_replay (a : EntryInput) (origin c d : Config) (l : Line) (s : LexState)
    (old depth code badCol : Nat) (scanned : ScannedReady a origin l s old depth code badCol)
    (nonzero : code ≠ 0) (twenty : s.nref+1=20)
    (ready : RecoveredReady a c s l.header.count depth l.next code badCol)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (todoF : c.todo = .stmt Recovery.stopBody :: .stmt advance :: marker l.header.s.base a.n)
    (todoV : d.todo = .stmt Refusal.stopBody :: .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.HeaderOrExit t u := by
  let env := commonEnv a (refusalState s depth) l.header.count l.header.count depth l.next code badCol
  let restF := .stmt advance :: marker l.header.s.base a.n
  let restV := .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n
  have inputsV := common_variant pair ready.reads
  obtain ⟨p,q,h1,g1,e1,f1,pair1,k1,j1,agree1F,agree1V,local1F,local1V⟩ :=
    RootScalarLocal.block (stage := .recovery l.header.s.base) (target := .recovery l.header.s.base) a
      {c with todo := .stmt (.seq stopSecond .breakLoop) :: restF}
      {d with todo := .stmt (.seq secondV .breakLoop) :: restV}
      stopFirst firstV env env _ _ Scalar.readonly
      (by
        intro name member
        simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
          first | exact Or.inl ⟨_,rfl,rfl⟩ | exact Or.inr ⟨by simp [Scalar.readonly],by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]⟩)
      Scalar.params (Split.live_todo ready.current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
      (agrees_of_inputs ready.reads) (agrees_of_inputs inputsV)
      (firstF l.next env (by simp [env,commonEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])) (first_execV env)
  let envF := ("$assignmentRhs297",u64 l.next)::env
  obtain ⟨r,v,h2,g2,e2,f2,pair2,k2,j2,agree2F,agree2V,local2F,local2V⟩ :=
    RootScalarLocal.block (stage := .recovery l.header.s.base) (target := .eof) a
      {p with todo := .stmt .breakLoop :: restF} {q with todo := .stmt .breakLoop :: restV}
      stopSecond secondV envF env _ _ Scalar.readonly
      (by
        intro name member
        simp only [Stages.readNames,Stages.coreNames,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> exact Or.inl ⟨_,rfl,rfl⟩)
      Scalar.params (Split.live_todo (Split.live_after (Split.live_todo ready.current.2.1 _) e1) _)
      (AttributeStep.pair_todo pair1 _ _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) agree1F agree1V
      (secondF l.next envF (by simp [envF,Hoare.CoreRules.Symbolic.read,Option.toExcept]))
      (second_execV l.next env (by simp [env,commonEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept]))
  have localEffect : Hoare.CoreRules.LocalEffect c.frame Scalar.readonly c.state r.state :=
    local1F.trans (by simpa only [e1.1] using local2F)
  have frame : r.frame = c.frame := e2.1.trans e1.1
  have callers : r.callers = c.callers := e2.2.1.trans e1.2.1
  have stateReads : Inputs r ((refusalState s depth).values "s@5117" ++
      [("count@5214",u64 l.header.count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) := by
    apply inputs_of_agrees agree2F
    simp [envF,env,commonEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have current := current_local ready.current frame callers localEffect ready.current.2.2.2.1 rfl rfl stateReads
  have facts := scanned_arithmetic scanned
  have stack := stack_paid (Recovery.stack_local ready.stack localEffect) (Nat.le_of_lt facts.2.2.2.2.1) facts.2.2.2.2.2.1
  have consumedRead : Inputs r [("consumed@5293",u64 l.next)] := inputs_of_agrees agree2F (by
    simp [envF,env,commonEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])
  have firstStepF : step lexerS3 c = .next {c with todo := .stmt stopFirst :: .stmt (.seq stopSecond .breakLoop) :: restF} := by
    simp only [step,perform,todoF,body_shapeF,performStmt,Pure.pure,Except.pure]; rfl
  have firstStepV : step inlineProgram d = .next {d with todo := .stmt firstV :: .stmt (.seq secondV .breakLoop) :: restV} := by
    simp only [step,perform,todoV,body_shapeV,performStmt,Pure.pure,Except.pure]; rfl
  have middleF : step lexerS3 p = .next {p with todo := .stmt stopSecond :: .stmt .breakLoop :: restF} := by
    simp only [step,perform,normal_todo h1,performStmt,Pure.pure,Except.pure]
  have middleV : step inlineProgram q = .next {q with todo := .stmt secondV :: .stmt .breakLoop :: restV} := by
    simp only [step,perform,normal_todo g1,performStmt,Pure.pure,Except.pure]
  have brokenF : step lexerS3 r = .next {r with todo := .loopBreak annotation :: outerRest} := by
    have law := Hoare.CoreRules.step_breakLoop lexerS3 r (rest := restF) (todo := .loopBreak annotation :: outerRest) (by rfl)
    simpa only [Split.restore_todo (normal_todo h2)] using law
  have brokenV : step inlineProgram v = .next {v with todo := .loopBreak Stages.annotation :: RootCode.outerRest} := by
    have law := Hoare.CoreRules.step_breakLoop inlineProgram v (rest := restV) (todo := .loopBreak Stages.annotation :: RootCode.outerRest) (by rfl)
    simpa only [Split.restore_todo (normal_todo g2)] using law
  let t := {r with todo := outerRest}
  let u := {v with todo := RootCode.outerRest}
  have exitF : step lexerS3 {r with todo := .loopBreak annotation :: outerRest} = .next t :=
    Hoare.CoreRules.step_loopBreak lexerS3 t (root_clauses (c := r) current stack)
  have readsV : Inputs v [("s@5117.base",u64 (refusalState s depth).base),("n@4773",u64 a.n),("count@5214",u64 l.header.count)] := by
    intro nv member
    have named : nv.1 ∈ Stages.coreNames := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl|rfl <;> simp [Stages.coreNames]
    apply ProjectionObservations.plain_reads S4Shape.V2.shapeRoot.locals.length _ _ nv.1 _
    change (Projection.config S4Shape.V2.shapeRoot.locals.length v).frame.read (Projection.config S4Shape.V2.shapeRoot.locals.length v).state nv.1 = .ok nv.2
    rw [←pair2.reads nv.1 named]
    apply stateReads nv
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl <;> simp [LexState.values]
  have exitV : step inlineProgram {v with todo := .loopBreak Stages.annotation :: RootCode.outerRest} = .next u :=
    Hoare.CoreRules.step_loopBreak inlineProgram u
      (PhysicalExit.literal_checks a v (refusalState s depth).base l.header.count
        current.2.2.2.1.2.2.2.2.1 current.1.1.1.1 stack.1 stack.2.1 readsV)
  have pathF : Path a c t :=
    (Split.Path.todoStep a ready.current.2.1 firstStepF).trans
      ((path_of_checked h1 (e1.weaken (fun _ h => h.elim))).trans
      ((Split.Path.todoStep a (Split.live_after (Split.live_todo ready.current.2.1 _) e1) middleF).trans
      ((path_of_checked h2 (e2.weaken (fun _ h => h.elim))).trans
      ((Split.Path.todoStep a current.2.1 brokenF).trans
        (Split.Path.todoStep a (Split.live_todo current.2.1 _) exitF)))))
  have pathV : RootPath.Prefix (rootWrites a) d u :=
    ⟨g1.count+1+(g2.count+1)+2,
      ((Steps.cons firstStepV g1.segment.path).trans (Steps.cons middleV g2.segment.path)).trans
        (Steps.cons brokenV (.single exitV)),
      CallLockstep.effect_bytes ((f1.trans f2).weaken (fun _ h => h.elim))⟩
  have ledger := scanned.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 nonzero
  have budget : RootBudget a {refusalState s depth with base := l.next} l.header.count := by
    simpa only [←recovered_eq] using ledger.1
  have exited : Exited a t :=
    ⟨refusalState s depth,l.header.count,l.next,current_todo current _,facts.2.2.1,
      Nat.le_of_lt facts.2.2.2.2.1,facts.2.2.2.2.2.1,(by intro small; change s.nref+1 < 20 at small; omega),
      stack,budget,consumedRead,rfl⟩
  have stepsF : Steps lexerS3 (h1.count+1+(h2.count+1)+2) c t :=
    ((Steps.cons firstStepF h1.segment.path).trans (Steps.cons middleF h2.segment.path)).trans
      (Steps.cons brokenF (.single exitF))
  exact ⟨t,u,⟨⟨h1.count+1+(h2.count+1)+2,by omega,stepsF,pathV⟩⟩,.eof,trivial,
    exited,AttributeStep.pair_todo pair2 _ _,
    Split.live_todo (Split.live_after (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) f2) _,rfl,trivial⟩

#print axioms break_replay
end SInline.RootRefusal.Stop
