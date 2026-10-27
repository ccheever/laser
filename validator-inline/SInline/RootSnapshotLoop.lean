import SInline.RootSnapshotAdmission

-- @ref LLP 0002.003#118-s4-the-route — induct on remaining saved records while replaying both actual restoration loops and preserving S3's copy invariant.
namespace SInline.RootSnapshotCopy.Loop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem finish (a : EntryInput) (count : Nat) (cap : count ≤ 5793) (remaining : Nat) :
    ∀ (c d : Config) (i : Nat) (previous : Option (List Nat)), count-i = remaining → i ≤ count →
      LiveFrame LaserFragment.fn_935 c → RootBuffers a c → Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) → LiveFrame inlineRoot d →
      Inv a c count paid i →
      Inputs c (Control.headerEnv i count) → Inputs d (headerV i count) →
      (previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) →
      ∃ t u,
        CopyPath a {c with todo := .loopHead copyPrep copyCond copyAnn copyBody previous :: c.todo} t ∧
        Nonempty (RootPath.Prefix (rootWrites a)
          {d with todo := .loopHead Control.prep Control.test Control.ann SnapshotCopy.body previous :: d.todo} u) ∧
        Effect inlineRoot d u (SavedWrites a) ∧ Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
        Inv a t count paid count ∧
        Keeps keep c t ∧ Keeps keep d u ∧ t.todo = c.todo ∧ u.todo = d.todo := by
  induction remaining with
  | zero =>
    intro c d i previous remaining bound live buffers pair liveV inv inputsF inputsV decrease
    obtain ⟨t,u,pathF,pathV,effectV,after,tInv,keepF,keepV,_,_,tailF,tailV⟩ := Admission.replay a c d i count previous
      live liveV inv pair inputsF inputsV bound cap decrease
    have equal : i = count := by omega
    exact ⟨t,u,pathF,pathV,effectV,after,by simpa only [equal] using tInv,keepF,keepV,by simpa [equal] using tailF,by simpa [equal] using tailV⟩
  | succ remaining ih =>
    intro c d i previous remainingEq bound live buffers pair liveV inv inputsF inputsV decrease
    have inside : i < count := by omega
    obtain ⟨p,q,admittedF,⟨admittedV⟩,effectV,paired,pInv,keepF,keepV,pInputs,qInputs,pTodo,qTodo⟩ :=
      Admission.replay a c d i count previous live liveV inv pair inputsF inputsV bound cap decrease
    let markerF := Task.loopNext copyPrep copyCond copyAnn copyBody [9007199254740991-i]
    let markerV := Task.loopNext Control.prep Control.test Control.ann SnapshotCopy.body [9007199254740991-i]
    have bodyTodoF : p.todo = .stmt copyBody :: markerF :: c.todo := by simpa [inside,markerF] using pTodo
    have bodyTodoV : q.todo = .stmt SnapshotCopy.body :: markerV :: d.todo := by simpa [inside,markerV] using qTodo
    have pLive := Split.live_after (Split.live_todo live _) admittedF.effect
    have pBuffers := root_buffers_after buffers admittedF.effect.1 admittedF.effect.2.2.2.2.2.1 admittedF.immutable
    obtain ⟨r,v,bodyF,bodyV,narrowF,narrowV,bodyPair,rStack,rCopied,bodyKeepF,bodyKeepV,rInputs,vInputs⟩ := body_replay a
      {p with todo := markerF :: c.todo} {q with todo := markerV :: d.todo} i count paid
      (Split.live_todo pInv.live _) pInv.buffers (AttributeStep.pair_todo paired _ _) (Split.live_todo (Split.live_after liveV effectV) _) pInv.stack pInv.copied inside cap pInputs qInputs
    have bodyEffectF := narrowF
    have bodyEffectV := narrowV
    have rInv : Inv a r count paid (i+1) := ⟨Split.live_after (Split.live_todo pInv.live _) bodyEffectF,
      root_buffers_after pInv.buffers bodyEffectF.1 bodyEffectF.2.2.2.2.2.1 bodyF.immutable,rStack,rCopied⟩
    have actualBodyF : CopyPath a p r := by
      have path := path_of_checked bodyF bodyEffectF
      simpa only [Split.restore_todo bodyTodoF] using path
    have actualBodyV : RootPath.Prefix (rootWrites a) q v := by
      have path : RootPath.Prefix (rootWrites a)
          {q with todo := .stmt SnapshotCopy.body :: markerV :: d.todo} v :=
        ⟨bodyV.count,bodyV.segment.path,CallLockstep.effect_bytes (bodyEffectV.weaken (fun _ wrote => saved_writes_root wrote))⟩
      simpa only [Split.restore_todo bodyTodoV] using path
    have rTodo : r.todo = Task.loopNext copyPrep copyCond copyAnn copyBody [9007199254740991-i] :: c.todo := normal_todo bodyF
    have vTodo : v.todo = Task.loopNext Control.prep Control.test Control.ann SnapshotCopy.body [9007199254740991-i] :: d.todo := normal_todo bodyV
    have nextF : step lexerS3 r = .next {r with todo :=
        (Task.loopHead copyPrep copyCond copyAnn copyBody (some [9007199254740991-i]) :: c.todo)} := by
      have law := step_loopNext lexerS3 {r with todo := c.todo} (prep := copyPrep)
        (cond := copyCond) (ann := copyAnn) (body := copyBody) (rank := [9007199254740991-i])
      simpa only [Split.restore_todo rTodo] using law
    have nextV : step inlineProgram v = .next {v with todo :=
        (Task.loopHead Control.prep Control.test Control.ann SnapshotCopy.body (some [9007199254740991-i]) :: d.todo)} := by
      have law := step_loopNext inlineProgram {v with todo := d.todo} (prep := Control.prep)
        (cond := Control.test) (ann := Control.ann) (body := SnapshotCopy.body) (rank := [9007199254740991-i])
      simpa only [Split.restore_todo vTodo] using law
    have rLive := Split.live_after (Split.live_todo pLive _) bodyEffectF
    have rBuffers := root_buffers_after pBuffers bodyEffectF.1 bodyEffectF.2.2.2.2.2.1 bodyF.immutable
    obtain ⟨t,u,restF,⟨restV⟩,restEffectV,final,tInv,restKeepF,restKeepV,tailF,tailV⟩ := ih
      {r with todo := c.todo} {v with todo := d.todo} (i+1) (some [9007199254740991-i]) (by omega) (by omega)
      (Split.live_todo rLive _) rBuffers (AttributeStep.pair_todo bodyPair _ _)
      (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after liveV effectV) _) bodyEffectV) _) (rInv.todo _) rInputs vInputs (Or.inr ⟨_,rfl,by omega⟩)
    exact ⟨t,u,admittedF.trans (actualBodyF.trans ((Split.Path.todoStep a rLive nextF).trans restF)),
      ⟨admittedV.trans (actualBodyV.trans ((⟨1,.single nextV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans restV))⟩,
      effectV.trans (bodyEffectV.trans restEffectV),final,tInv,keepF.trans (bodyKeepF.trans restKeepF),
      keepV.trans (bodyKeepV.trans restKeepV),tailF,tailV⟩

theorem replay (a : EntryInput) (c d : Config) (count paid : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Inputs c (Control.headerEnv 0 count)) (inputsV : Inputs d (headerV 0 count)) :
    ∃ t u, Checked lexerS3 a copyLoop c .normal [] t ∧
      Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt SnapshotCopy.loop :: d.todo} u) ∧
      Effect LaserFragment.fn_935 c t (SavedWrites a) ∧ Effect inlineRoot d u (SavedWrites a) ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ IndentStack a t a.scratch count paid ∧
      IndentStack a t (savedBase a) count paid ∧ Keeps keep c t ∧ Keeps keep d u ∧ u.todo = d.todo := by
  have inv : Inv a c count paid 0 := ⟨live,buffers,stack,by constructor <;> intro j hj <;> omega⟩
  obtain ⟨t,u,pathF,⟨pathV⟩,effectV,after,tInv,keepF,keepV,tailF,tailV⟩ :=
    finish a count stack.2.1 count c d 0 none (by omega) (by omega) live buffers pair liveV inv inputsF inputsV (Or.inl rfl)
  have firstF : step lexerS3 {c with todo := .stmt copyLoop :: c.todo} =
      .next {c with todo := .loopHead copyPrep copyCond copyAnn copyBody none :: c.todo} := by
    rw [copy_loop_shape]; rfl
  have firstV : step inlineProgram {d with todo := .stmt SnapshotCopy.loop :: d.todo} =
      .next {d with todo := .loopHead Control.prep Control.test Control.ann SnapshotCopy.body none :: d.todo} := by
    rw [loop_shape]; rfl
  have source : Checked lexerS3 a copyLoop c .normal [] t := by
    refine ⟨pathF.count+1,.normal (.cons firstF pathF.steps) tailF pathF.effect.2.1,?_,pathF.immutable⟩
    simp only [AccessSafe,firstF]
    exact ⟨Or.inl rfl,pathF.safe⟩
  exact ⟨t,u,source,⟨(⟨1,.single firstV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) _ _).trans pathV⟩,
    pathF.effect,effectV,after,tInv.stack,saved_stack_of_copied tInv.stack tInv.copied.1 tInv.copied.2,
    keepF,keepV,tailV⟩

#print axioms finish
#print axioms replay
end SInline.RootSnapshotCopy.Loop
