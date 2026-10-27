import SInline.RootAttributeAdmission

-- @ref LLP 0002.003#118-s4-the-route — pair all attribute stores by remaining-iteration induction, with complete source effects.
namespace SInline.RootAttributeLoop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem finish (a : EntryInput) (count : Nat) (cap : count ≤ 5793) (remaining : Nat) :
    ∀ (c d : Config) (i : Nat) (previous : Option (List Nat)), count-i = remaining → i ≤ count →
      LiveFrame LaserFragment.fn_935 c → RootBuffers a c → Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) → LiveFrame inlineRoot d →
      Inputs c (Structural.headerEnv i count) → Inputs d (AttributeCode.headerEnv i count) →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t u,
        AttrPath a {c with todo := .loopHead attrLoopPrep attrLoopCond attrAnn attrBody previous :: c.todo} t ∧
        Nonempty (RootPath.Prefix (AttrWrites a)
          {d with todo := .loopHead AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body previous :: d.todo} u) ∧
        Effect inlineRoot d u (AttrWrites a) ∧ Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
        Keeps keep c t ∧ Keeps keep d u ∧ t.todo = c.todo ∧ u.todo = d.todo := by
  induction remaining with
  | zero =>
    intro c d i previous remaining bound live buffers pair liveV inputsF inputsV decrease
    obtain ⟨t,u,pathF,pathV,effectV,after,keepF,keepV,_,_,tailF,tailV⟩ := RootAttributeAdmission.replay a c d i count previous
      live liveV pair inputsF inputsV bound cap decrease
    have equal : i = count := by omega
    exact ⟨t,u,pathF,pathV,effectV,after,keepF,keepV,by simpa [equal] using tailF,by simpa [equal] using tailV⟩
  | succ remaining ih =>
    intro c d i previous remainingEq bound live buffers pair liveV inputsF inputsV decrease
    have inside : i < count := by omega
    obtain ⟨p,q,admittedF,⟨admittedV⟩,effectV,paired,keepF,keepV,pInputs,qInputs,pTodo,qTodo⟩ :=
      RootAttributeAdmission.replay a c d i count previous live liveV pair inputsF inputsV bound cap decrease
    let markerF := Task.loopNext attrLoopPrep attrLoopCond attrAnn attrBody [9007199254740991-i]
    let markerV := Task.loopNext AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body [9007199254740991-i]
    have bodyTodoF : p.todo = .stmt attrBody :: markerF :: c.todo := by simpa [inside,markerF] using pTodo
    have bodyTodoV : q.todo = .stmt AttributeCode.body :: markerV :: d.todo := by simpa [inside,markerV] using qTodo
    have qLive := Split.live_after (Split.live_todo liveV _) effectV
    have pLive := Split.live_after (Split.live_todo live _) admittedF.effect
    have pBuffers := root_buffers_after buffers admittedF.effect.1 admittedF.effect.2.2.2.2.2.1 admittedF.immutable
    obtain ⟨r,v,bodyF,bodyV,bodyEffectF,bodyEffectV,bodyPair,bodyKeepF,bodyKeepV,rInputs,vInputs⟩ := RootAttributeStep.replay a
      {p with todo := markerF :: c.todo} {q with todo := markerV :: d.todo} i count
      (Split.live_todo pLive _) pBuffers (Split.live_todo qLive _) (AttributeStep.pair_todo paired _ _) inside cap pInputs qInputs
    have actualBodyF : AttrPath a p r := by
      have path := path_of_checked bodyF bodyEffectF
      simpa only [Split.restore_todo bodyTodoF] using path
    have actualBodyV : RootPath.Prefix (AttrWrites a) q v := by
      have path : RootPath.Prefix (AttrWrites a)
          {q with todo := .stmt AttributeCode.body :: markerV :: d.todo} v :=
        ⟨bodyV.count,bodyV.segment.path,CallLockstep.effect_bytes bodyEffectV⟩
      simpa only [Split.restore_todo bodyTodoV] using path
    have rTodo : r.todo = Task.loopNext attrLoopPrep attrLoopCond attrAnn attrBody [9007199254740991-i] :: c.todo := normal_todo bodyF
    have vTodo : v.todo = Task.loopNext AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body [9007199254740991-i] :: d.todo := normal_todo bodyV
    have nextF : step lexerS3 r = .next {r with todo :=
        (Task.loopHead attrLoopPrep attrLoopCond attrAnn attrBody (some [9007199254740991-i]) :: c.todo)} := by
      have law := step_loopNext lexerS3 {r with todo := c.todo} (prep := attrLoopPrep)
        (cond := attrLoopCond) (ann := attrAnn) (body := attrBody) (rank := [9007199254740991-i])
      simpa only [Split.restore_todo rTodo] using law
    have nextV : step inlineProgram v = .next {v with todo :=
        (Task.loopHead AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body (some [9007199254740991-i]) :: d.todo)} := by
      have law := step_loopNext inlineProgram {v with todo := d.todo} (prep := AttributeCode.prep)
        (cond := AttributeCode.test) (ann := AttributeCode.ann) (body := AttributeCode.body) (rank := [9007199254740991-i])
      simpa only [Split.restore_todo vTodo] using law
    have rLive := Split.live_after (Split.live_todo pLive _) bodyEffectF
    have rBuffers := root_buffers_after pBuffers bodyEffectF.1 bodyEffectF.2.2.2.2.2.1 bodyF.immutable
    obtain ⟨t,u,restF,⟨restV⟩,restEffectV,final,restKeepF,restKeepV,tailF,tailV⟩ := ih
      {r with todo := c.todo} {v with todo := d.todo} (i+1) (some [9007199254740991-i]) (by omega) (by omega)
      (Split.live_todo rLive _) rBuffers (AttributeStep.pair_todo bodyPair _ _) (Split.live_todo (Split.live_after (Split.live_todo qLive _) bodyEffectV) _) rInputs vInputs (Or.inr ⟨_,rfl,by omega⟩)
    exact ⟨t,u,admittedF.trans (actualBodyF.trans ((Split.Path.todoStep a rLive nextF).trans restF)),
      ⟨admittedV.trans (actualBodyV.trans ((⟨1,.single nextV,.refl _ _⟩ : RootPath.Prefix (AttrWrites a) _ _).trans restV))⟩,
      effectV.trans (bodyEffectV.trans restEffectV),final,keepF.trans (bodyKeepF.trans restKeepF),
      keepV.trans (bodyKeepV.trans restKeepV),tailF,tailV⟩

theorem replay (a : EntryInput) (c d : Config) (count : Nat) (cap : count ≤ 5793)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputsF : Inputs c (Structural.headerEnv 0 count)) (inputsV : Inputs d (AttributeCode.headerEnv 0 count)) :
    ∃ t u, Checked lexerS3 a attrLoop c .normal [] t ∧
      Nonempty (RootPath.Prefix (AttrWrites a) {d with todo := .stmt AttributeCode.loop :: d.todo} u) ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Effect inlineRoot d u (AttrWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧ u.todo = d.todo := by
  obtain ⟨t,u,pathF,⟨pathV⟩,effectV,after,keepF,keepV,tailF,tailV⟩ := finish a count cap count c d 0 none
    (by omega) (by omega) live buffers pair liveV inputsF inputsV (Or.inl rfl)
  have firstF : step lexerS3 {c with todo := .stmt attrLoop :: c.todo} =
      .next {c with todo := .loopHead attrLoopPrep attrLoopCond attrAnn attrBody none :: c.todo} := by rw [attrLoop_shape]; rfl
  have firstV : step inlineProgram {d with todo := .stmt AttributeCode.loop :: d.todo} =
      .next {d with todo := .loopHead AttributeCode.prep AttributeCode.test AttributeCode.ann AttributeCode.body none :: d.todo} := by
    rw [AttributeCode.loop_shape]; rfl
  have source : Checked lexerS3 a attrLoop c .normal [] t := by
    refine ⟨pathF.count+1,.normal (.cons firstF pathF.steps) tailF pathF.effect.2.1,?_,pathF.immutable⟩
    simp only [AccessSafe,firstF]
    exact ⟨Or.inl rfl,pathF.safe⟩
  exact ⟨t,u,source,⟨(⟨1,.single firstV,.refl _ _⟩ : RootPath.Prefix (AttrWrites a) _ _).trans pathV⟩,
    pathF.effect,effectV,after,keepF,keepV,tailV⟩

#print axioms finish
#print axioms replay
end SInline.RootAttributeLoop
