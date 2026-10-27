import SInline.RootRestoreStep

-- @ref LLP 0002.003#118-s4-the-route — induct on remaining saved records while replaying both actual restoration loops and preserving S3's copy invariant.
namespace SInline.RootRefusal.RestoreLoop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem finish (a : EntryInput) (count : Nat) (cap : count ≤ 5793) (remaining : Nat) :
    ∀ (c d : Config) (i : Nat) (previous : Option (List Nat)), count-i = remaining → i ≤ count →
      LiveFrame LaserFragment.fn_935 c → RootBuffers a c → Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) → LiveFrame inlineRoot d →
      CopyInv a c s count savedDepth next refusal badCol i →
      Inputs c (CopyControl.headerEnv i count) → Inputs d (RestoreControl.headerV i count) →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t u,
        Path a {c with todo := .loopHead copyPrep copyTest copyAnn copyBody previous :: c.todo} t ∧
        Nonempty (RootPath.Prefix (rootWrites a)
          {d with todo := .loopHead CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body previous :: d.todo} u) ∧
        Effect inlineRoot d u (rootWrites a) ∧ Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
        CopyInv a t s count savedDepth next refusal badCol count ∧
        Keeps keep c t ∧ Keeps keep d u ∧ t.todo = c.todo ∧ u.todo = d.todo := by
  induction remaining with
  | zero =>
    intro c d i previous remaining bound live buffers pair liveV inv inputsF inputsV decrease
    obtain ⟨t,u,pathF,pathV,effectV,after,tInv,keepF,keepV,_,_,tailF,tailV⟩ := RestoreAdmission.replay a c d i count previous
      live liveV inv pair inputsF inputsV bound cap decrease
    have equal : i = count := by omega
    exact ⟨t,u,pathF,pathV,effectV,after,by simpa only [equal] using tInv,keepF,keepV,by simpa [equal] using tailF,by simpa [equal] using tailV⟩
  | succ remaining ih =>
    intro c d i previous remainingEq bound live buffers pair liveV inv inputsF inputsV decrease
    have inside : i < count := by omega
    obtain ⟨p,q,admittedF,⟨admittedV⟩,effectV,paired,pInv,keepF,keepV,pInputs,qInputs,pTodo,qTodo⟩ :=
      RestoreAdmission.replay a c d i count previous live liveV inv pair inputsF inputsV bound cap decrease
    let markerF := Task.loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i]
    let markerV := Task.loopNext CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body [9007199254740991-i]
    have bodyTodoF : p.todo = .stmt copyBody :: markerF :: c.todo := by simpa [inside,markerF] using pTodo
    have bodyTodoV : q.todo = .stmt CopyCode.body :: markerV :: d.todo := by simpa [inside,markerV] using qTodo
    have qLive := Split.live_after (Split.live_todo liveV _) effectV
    have pLive := Split.live_after (Split.live_todo live _) admittedF.effect
    have pBuffers := root_buffers_after buffers admittedF.effect.1 admittedF.effect.2.2.2.2.2.1 admittedF.immutable
    obtain ⟨r,v,bodyF,bodyV,bodyEffectF,bodyEffectV,bodyPair,rInv,bodyKeepF,bodyKeepV,rInputs,vInputs⟩ := RestoreStep.replay a
      {p with todo := markerF :: c.todo} {q with todo := markerV :: d.todo} i count
      (pInv.todo _) (Split.live_todo qLive _) (AttributeStep.pair_todo paired _ _) inside pInputs qInputs
    have actualBodyF : Path a p r := by
      have path := path_of_checked bodyF bodyEffectF
      simpa only [Split.restore_todo bodyTodoF] using path
    have actualBodyV : RootPath.Prefix (rootWrites a) q v := by
      have path : RootPath.Prefix (rootWrites a)
          {q with todo := .stmt CopyCode.body :: markerV :: d.todo} v :=
        ⟨bodyV.count,bodyV.segment.path,CallLockstep.effect_bytes bodyEffectV⟩
      simpa only [Split.restore_todo bodyTodoV] using path
    have rTodo : r.todo = Task.loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i] :: c.todo := normal_todo bodyF
    have vTodo : v.todo = Task.loopNext CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body [9007199254740991-i] :: d.todo := normal_todo bodyV
    have nextF : step lexerS3 r = .next {r with todo :=
        (Task.loopHead copyPrep copyTest copyAnn copyBody (some [9007199254740991-i]) :: c.todo)} := by
      have law := step_loopNext lexerS3 {r with todo := c.todo} (prep := copyPrep)
        (cond := copyTest) (ann := copyAnn) (body := copyBody) (rank := [9007199254740991-i])
      simpa only [Split.restore_todo rTodo] using law
    have nextV : step inlineProgram v = .next {v with todo :=
        (Task.loopHead CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body (some [9007199254740991-i]) :: d.todo)} := by
      have law := step_loopNext inlineProgram {v with todo := d.todo} (prep := CopyControl.prep)
        (cond := CopyControl.test) (ann := CopyControl.ann) (body := CopyCode.body) (rank := [9007199254740991-i])
      simpa only [Split.restore_todo vTodo] using law
    have rLive := Split.live_after (Split.live_todo pLive _) bodyEffectF
    have rBuffers := root_buffers_after pBuffers bodyEffectF.1 bodyEffectF.2.2.2.2.2.1 bodyF.immutable
    obtain ⟨t,u,restF,⟨restV⟩,restEffectV,final,tInv,restKeepF,restKeepV,tailF,tailV⟩ := ih
      {r with todo := c.todo} {v with todo := d.todo} (i+1) (some [9007199254740991-i]) (by omega) (by omega)
      (Split.live_todo rLive _) rBuffers (AttributeStep.pair_todo bodyPair _ _) (Split.live_todo (Split.live_after (Split.live_todo qLive _) bodyEffectV) _) (rInv.todo _) rInputs vInputs (Or.inr ⟨_,rfl,by omega⟩)
    exact ⟨t,u,admittedF.trans (actualBodyF.trans ((Split.Path.todoStep a rLive nextF).trans restF)),
      ⟨admittedV.trans (actualBodyV.trans ((⟨1,.single nextV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans restV))⟩,
      effectV.trans (bodyEffectV.trans restEffectV),final,tInv,keepF.trans (bodyKeepF.trans restKeepF),
      keepV.trans (bodyKeepV.trans restKeepV),tailF,tailV⟩

theorem replay (a : EntryInput) (c d : Config) (count : Nat)
    (ready : Ready a c s count savedDepth next refusal badCol)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputsF : Inputs c (CopyControl.headerEnv 0 count)) (inputsV : Inputs d (RestoreControl.headerV 0 count)) :
    ∃ t u, Checked lexerS3 a copyLoop c .normal [] t ∧
      Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt CopyCode.loop :: d.todo} u) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect inlineRoot d u (rootWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Ready a t s count savedDepth next refusal badCol ∧
      IndentStack a t a.scratch count s.base ∧ Keeps keep c t ∧ Keeps keep d u ∧ u.todo = d.todo := by
  have inv : CopyInv a c s count savedDepth next refusal badCol 0 :=
    ⟨ready,by intro j hj; omega,by intro j hj; omega⟩
  obtain ⟨t,u,pathF,⟨pathV⟩,effectV,after,tInv,keepF,keepV,tailF,tailV⟩ :=
    finish a count ready.saved.2.1 count c d 0 none (by omega) (by omega)
      ready.live ready.buffers pair liveV inv inputsF inputsV (Or.inl rfl)
  have firstF : step lexerS3 {c with todo := .stmt copyLoop :: c.todo} =
      .next {c with todo := .loopHead copyPrep copyTest copyAnn copyBody none :: c.todo} := by
    rw [CopyControl.source_loop]; rfl
  have firstV : step inlineProgram {d with todo := .stmt CopyCode.loop :: d.todo} =
      .next {d with todo := .loopHead CopyControl.prep CopyControl.test CopyControl.ann CopyCode.body none :: d.todo} := by
    rw [CopyControl.loop_shape]; rfl
  have source : Checked lexerS3 a copyLoop c .normal [] t := by
    refine ⟨pathF.count+1,.normal (.cons firstF pathF.steps) tailF pathF.effect.2.1,?_,pathF.immutable⟩
    simp only [AccessSafe,firstF]
    exact ⟨Or.inl rfl,pathF.safe⟩
  exact ⟨t,u,source,⟨(⟨1,.single firstV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans pathV⟩,
    pathF.effect,effectV,after,tInv.ready,stack_transport tInv.ready.saved tInv.prefixLevels tInv.copied,
    keepF,keepV,tailV⟩

#print axioms finish
#print axioms replay
end SInline.RootRefusal.RestoreLoop
