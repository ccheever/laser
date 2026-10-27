import SInline.RootRefusalWrites
import S4Shape.V2.RootJoint.RefusalIncrementCode

-- @ref LLP 0002.003#118-s4-the-route — pair refusal-count installation and retain the recovered source invariant for both continuations.
namespace SInline.RootRefusal.Increment
open S4Shape.V2.RootJoint.Refusal.Increment
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (a : EntryInput) (c d : Config) (s : LexState) (count depth next code badCol : Nat)
    (written : Written a c s count depth next code badCol) (liveV : LiveFrame inlineRoot d) (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (restF restV : List Task)
    (todoF : c.todo = .stmt Recovery.incPart :: .stmt (.seq Recovery.setRef Recovery.stopPart) :: restF)
    (todoV : d.todo = .stmt Refusal.incPart :: .stmt (.seq Refusal.setRef Refusal.stopPart) :: restV)
    (index : s.nref < 20) :
    ∃ t u, Path a c t ∧ Nonempty (RootPath.Prefix (rootWrites a) d u) ∧
      Effect inlineRoot d u (rootWrites a) ∧ Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      RecoveredReady a t s count depth next code badCol ∧
      t.todo = .stmt Recovery.stopPart :: restF ∧ u.todo = .stmt Refusal.stopPart :: restV := by
  let env := commonEnv a (depthState s depth) count count depth next code badCol
  let envF := ("$compoundPlace293",u64 s.nref)::env
  have sourceReads : Inputs c env := fun nv member => written.reads nv (List.mem_cons_of_mem _ member)
  have readsV := common_variant pair sourceReads
  obtain ⟨p,q,h1,g1,e1,f1,pair1,k1,j1,agree1F,agree1V,local1F,local1V⟩ :=
    RootScalarLocal.block (stage := .recovery base) (target := .recovery base) a
      {c with todo := .stmt (.seq Recovery.setRef Recovery.stopPart) :: restF}
      {d with todo := .stmt (.seq Refusal.setRef Refusal.stopPart) :: restV}
      Recovery.incPart Refusal.incPart envF env _ _ Scalar.readonly
      (by
        intro name member
        simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
          first | exact Or.inl ⟨_,rfl,rfl⟩ | exact Or.inr ⟨by simp [Scalar.readonly],by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]⟩)
      Scalar.params (Split.live_todo written.live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
      (agrees_of_inputs written.reads) (agrees_of_inputs readsV)
      (incF s.nref envF index (by simp [envF,Hoare.CoreRules.Symbolic.read,Option.toExcept]))
      (incV s.nref env index (by simp [env,commonEnv,depthState,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept]))
  let incEnvF := ("$assignmentRhs294",u64 1)::envF
  obtain ⟨t,u,h2,g2,e2,f2,pair2,k2,j2,agree2F,agree2V,local2F,local2V⟩ :=
    RootScalarLocal.block (stage := .recovery base) (target := .recovery base) a
      {p with todo := .stmt Recovery.stopPart :: restF} {q with todo := .stmt Refusal.stopPart :: restV}
      Recovery.setRef Refusal.setRef incEnvF env _ _ Scalar.readonly
      (by
        intro name member
        simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
          first | exact Or.inl ⟨_,rfl,rfl⟩ | exact Or.inr ⟨by simp [Scalar.readonly],by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]⟩)
      Scalar.params (Split.live_todo (Split.live_after (Split.live_todo written.live _) e1) _)
      (AttributeStep.pair_todo pair1 _ _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f1) _) agree1F agree1V
      (setF s.nref incEnvF (by simp [incEnvF,envF,Hoare.CoreRules.Symbolic.read,Option.toExcept])
        (by simp [incEnvF,Hoare.CoreRules.Symbolic.read,Option.toExcept]))
      (setV s.nref env (by simp [env,commonEnv,depthState,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept]))
  have firstF : Path a c p := by
    simpa only [Split.restore_todo todoF] using path_of_checked h1 (e1.weaken (fun _ h => h.elim))
  have firstV : RootPath.Prefix (rootWrites a) d q := by
    simpa only [Split.restore_todo todoV] using
      (⟨g1.count,g1.segment.path,CallLockstep.effect_bytes (f1.weaken (fun _ h => h.elim))⟩ : RootPath.Prefix (rootWrites a)
        {d with todo := .stmt Refusal.incPart :: .stmt (.seq Refusal.setRef Refusal.stopPart) :: restV} q)
  have adminF : step lexerS3 p = .next {p with todo := .stmt Recovery.setRef :: .stmt Recovery.stopPart :: restF} := by
    simp only [step,perform,normal_todo h1,performStmt,Pure.pure,Except.pure]
  have adminV : step inlineProgram q = .next {q with todo := .stmt Refusal.setRef :: .stmt Refusal.stopPart :: restV} := by
    simp only [step,perform,normal_todo g1,performStmt,Pure.pure,Except.pure]
  have pathF := firstF.trans ((Split.Path.todoStep a (Split.live_after written.live firstF.effect) adminF).trans
    (path_of_checked h2 (e2.weaken (fun _ h => h.elim))))
  have pathV := firstV.trans ((⟨1,.single adminV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans
    ⟨g2.count,g2.segment.path,CallLockstep.effect_bytes (f2.weaken (fun _ h => h.elim))⟩)
  have localEffect : Hoare.CoreRules.LocalEffect c.frame Scalar.readonly c.state t.state :=
    local1F.trans (by simpa only [e1.1] using local2F)
  have frame : t.frame = c.frame := e2.1.trans e1.1
  have callers : t.callers = c.callers := e2.2.1.trans e1.2.1
  have reads : Inputs t (commonEnv a (refusalState s depth) count count depth next code badCol) := by
    apply inputs_of_agrees agree2F
    simp [incEnvF,envF,env,commonEnv,depthState,refusalState,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have bounded : (refusalState s depth).Bounded a :=
    ⟨written.bounded.1,by change s.nref+1 ≤ 20; omega,written.bounded.2.2⟩
  have current : Current a t (refusalState s depth) count := by
    refine ⟨⟨context_of_same_bytes written.buffers.1 frame localEffect.2.1 localEffect.2.2.1,frame ▸ written.buffers.2⟩,
      Split.live_after written.live pathF.effect,callers.trans written.callers,bounded,current_reads reads,
      tokenPrefix_of_same_bytes written.tokens localEffect.2.1 localEffect.2.2.1,?_⟩
    simpa only [RefusalPrefix,Initialized,localEffect.2.1,localEffect.2.2.1,refusalState,depthState] using written.refs
  exact ⟨t,u,pathF,⟨pathV⟩,(f1.trans f2).weaken (fun _ h => h.elim),pair2,
    ⟨current,reads,Recovery.stack_local written.stack localEffect⟩,normal_todo h2,normal_todo g2⟩

#print axioms replay
end SInline.RootRefusal.Increment
