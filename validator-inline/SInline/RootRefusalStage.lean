import SInline.RootRefusalStop
import SInline.RootCheckpoints

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — the whole refusal route is one actual paired root execution for both fields.
namespace SInline.RootRefusal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal S4Shape.V2.RootMemory RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (a : EntryInput) (base : Nat) :
    ∀ c d, RootCheckpoints.Facts a (.recovery base) c d →
      c.frame.read c.state "refusal@6753" ≠ .ok (u32 0) →
      ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.HeaderOrExit t u := by
  intro c d aligned notZero
  obtain ⟨l,s,old,depth,code,badCol,baseEq,scanned⟩ := aligned.source
  have pair := aligned.pair
  have todoV := aligned.todo
  subst base
  have codeRead := scanned.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("refusal@6753",u32 code) (by simp)
  have nonzero : code ≠ 0 := by intro zero; subst code; exact notZero codeRead
  have facts := scanned_arithmetic scanned
  obtain ⟨p,q,selectedF,⟨selectedV⟩,selectedEffectV,pair1,frame1,callers1,local1,reads1,pTodo,qTodo⟩ :=
    select_replay a c d l s old depth code badCol scanned aligned.live pair todoV nonzero
  let restF := .stmt advance :: marker l.header.s.base a.n
  let restV := .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n
  let setupRestF := .stmt Recovery.depthAndId :: .stmt Recovery.otherFields :: restF
  let setupRestV := .stmt (.seq Refusal.depthPart RefusalFieldCode.idPart) :: .stmt RefusalFieldCode.other :: restV
  let pf := {p with todo := .stmt Recovery.restoreSetup :: setupRestF}
  let qv := {q with todo := .stmt CopyCode.setup :: setupRestV}
  have adminF : Steps lexerS3 2 p pf := by
    have first : step lexerS3 p = .next {p with todo := .stmt (.seq Recovery.restoreSetup Recovery.depthAndId) :: .stmt Recovery.otherFields :: restF} := by
      simp only [step,perform,pTodo,Recovery.refused_shape,performStmt,Pure.pure,Except.pure]; rfl
    exact Steps.cons first (.single rfl)
  have adminV : Steps inlineProgram 2 q qv := by
    have first : step inlineProgram q = .next {q with todo := .stmt (.seq CopyCode.setup (.seq Refusal.depthPart RefusalFieldCode.idPart)) :: .stmt RefusalFieldCode.other :: restV} := by
      simp only [step,perform,qTodo,Refusal.refused_shape,performStmt,Pure.pure,Except.pure]; rfl
    exact Steps.cons first (.single rfl)
  obtain ⟨r,v,restoreF,⟨restoreV⟩,restoreEffectF,restoreEffectV,pair2,ready2,stack2,tailV2⟩ :=
    restore_replay a c {p with todo := setupRestF} {q with todo := setupRestV} l s old depth code badCol scanned
      (Split.live_todo (Split.live_after scanned.2.1.2.1 selectedF.effect) _) frame1 callers1 local1 reads1
      (Split.live_todo (Split.live_after aligned.live selectedEffectV) _)
      (AttributeStep.pair_todo pair1 _ _)
  have tailF2 : r.todo = setupRestF := normal_todo restoreF
  let depthRestF := .stmt Recovery.idPart :: .stmt Recovery.otherFields :: restF
  let depthRestV := .stmt RefusalFieldCode.idPart :: .stmt RefusalFieldCode.other :: restV
  let rf := {r with todo := .stmt Recovery.depthPart :: depthRestF}
  let vv := {v with todo := .stmt Refusal.depthPart :: depthRestV}
  have depthAdminF : step lexerS3 r = .next rf := by
    simp only [step,perform,tailF2,setupRestF,Recovery.depth_id_shape,performStmt,Pure.pure,Except.pure]; rfl
  have depthAdminV : step inlineProgram v = .next vv := by
    simp only [step,perform,tailV2,setupRestV,performStmt,Pure.pure,Except.pure]; rfl
  obtain ⟨m,n,depthF,depthV,depthEffectF,depthEffectV,pair3,ready3,idReads⟩ := depth_replay a
    {r with todo := depthRestF} {v with todo := depthRestV} s l.header.count depth l.next code badCol
    (ready2.todo _) stack2 facts.2.2.2.2.2.2.1
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after aligned.live selectedEffectV) _) restoreEffectV) _)
    (AttributeStep.pair_todo pair2 _ _)
  have liveN : LiveFrame inlineRoot n := Split.live_after
    (Split.live_todo (Split.live_after (Split.live_todo (Split.live_after aligned.live selectedEffectV) _) restoreEffectV) _) depthEffectV
  have mTodo : m.todo = depthRestF := normal_todo depthF
  have nTodo : n.todo = depthRestV := normal_todo depthV
  obtain ⟨w,x,fieldsF,⟨fieldsV⟩,fieldsEffectV,pair4,written4,wTodo,xTodo⟩ := fields_replay a m n s l.header.count depth l.next code badCol
    ready3 liveN pair3 restF restV mTodo nTodo facts.1 ⟨Nat.pos_of_ne_zero nonzero,scanned.2.2.2.2.2.2.2.2.1⟩
    ⟨facts.2.1,facts.2.2.1⟩ ⟨facts.2.2.2.2.2.2.2.2.1,facts.2.2.2.2.2.2.2.2.2⟩ idReads
  obtain ⟨y,z,incrementF,⟨incrementV⟩,incrementEffectV,pair5,ready5,yTodo,zTodo⟩ := Increment.replay a w x s l.header.count depth l.next code badCol
    written4 (Split.live_after liveN fieldsEffectV) pair4 restF restV wTodo xTodo facts.1
  obtain ⟨t,u,⟨last⟩,after⟩ := Stop.replay a c y z l s old depth code badCol scanned nonzero ready5 (Split.live_after (Split.live_after liveN fieldsEffectV) incrementEffectV) pair5 yTodo zTodo
  have beforeF : Steps lexerS3 (selectedF.count+2+restoreF.count+1+depthF.count+fieldsF.count+incrementF.count) c y :=
    (((((selectedF.steps.trans adminF).trans restoreF.segment.path).trans (.single depthAdminF)).trans
      depthF.segment.path).trans fieldsF.steps).trans incrementF.steps
  have beforeV : RootPath.Prefix (rootWrites a) d z :=
    selectedV.trans ((⟨2,adminV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) q qv).trans
      (restoreV.trans ((⟨1,.single depthAdminV,.refl _ _⟩ : RootPath.Prefix (rootWrites a) v vv).trans
      ((⟨depthV.count,depthV.segment.path,CallLockstep.effect_bytes (depthEffectV.weaken (fun _ h => h.elim))⟩ : RootPath.Prefix (rootWrites a) vv n).trans
      (fieldsV.trans incrementV)))))
  exact ⟨t,u,⟨⟨selectedF.count+2+restoreF.count+1+depthF.count+fieldsF.count+incrementF.count+last.count,
    by have := last.positive; omega,beforeF.trans last.frozen,beforeV.trans last.variant⟩⟩,after⟩

#print axioms replay
end SInline.RootRefusal
