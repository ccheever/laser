import SInline.RootScalarLocal
import SInline.RootPairedBlocks
import S4Shape.V2.RootJoint.RefusalScalar
import SInline.RootRestoreLoop

-- @ref LLP 0002.003#118-s4-the-route — compose count restoration and the complete actual saved-to-live loop in the joint relation.
namespace SInline.RootRefusal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem common_variant (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputs : Inputs c (commonEnv a s old count depth next refusal badCol)) :
    Inputs d (commonEnv a s old count depth next refusal badCol) := by
  intro nv member
  have named : nv.1 ∈ Stages.readNames (.recovery base) := by
    simp only [commonEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;>
      simp [Stages.readNames,Stages.coreNames,Stages.lineNames]
  exact ProjectionObservations.plain_reads _ _ _ nv.1 _ ((pair.reads nv.1 named).symm.trans (inputs nv member))

theorem restore_replay (a : EntryInput) (origin c d : Config) (l : Line) (s : LexState)
    (old depth refusal badCol : Nat) (scanned : ScannedReady a origin l s old depth refusal badCol)
    (live : LiveFrame LaserFragment.fn_935 c) (frame : c.frame = origin.frame) (callers : c.callers = origin.callers)
    (before : Hoare.CoreRules.LocalEffect origin.frame readonly origin.state c.state)
    (reads : Inputs c (commonEnv a s old l.header.count depth l.next refusal badCol))
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    ∃ t u, Checked lexerS3 a Recovery.restoreSetup c .normal [] t ∧
      Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt CopyCode.setup :: d.todo} u) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect inlineRoot d u (rootWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Ready a t s l.header.count depth l.next refusal badCol ∧
      IndentStack a t a.scratch l.header.count s.base ∧ u.todo = d.todo := by
  let count := l.header.count
  have readsV := common_variant pair reads
  obtain ⟨p,q,h1,g1,e1,f1,pair1,k1,j1,a1,b1,local1,variantLocal1⟩ := RootScalarLocal.block (stage := .recovery base) (target := .recovery base) a
    {c with todo := .stmt (.seq Recovery.restoreRange (.seq Recovery.restoreCursor copyLoop)) :: c.todo} {d with todo := .stmt (.seq Refusal.restoreRange (.seq Refusal.restoreCursor CopyCode.loop)) :: d.todo}
    Recovery.restoreLead Refusal.restoreLead (commonEnv a s old count depth l.next refusal badCol) (commonEnv a s old count depth l.next refusal badCol) (leadEnv a s old count depth l.next refusal badCol) (Scalar.leadV a s old count depth l.next refusal badCol)
    Scalar.readonly (by
      intro name member
      simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
        first | exact Or.inl ⟨_,rfl,rfl⟩ | exact Or.inr ⟨by simp [Scalar.readonly],by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]⟩) Scalar.params
    (Split.live_todo live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    (agrees_of_inputs reads) (agrees_of_inputs readsV)
    (Scalar.leadF a s old count depth l.next refusal badCol) (Scalar.lead a s old count depth l.next refusal badCol)
  have target1 := Split.live_after (Split.live_todo liveV _) f1
  have common1 : Inputs p (commonEnv a s count count depth l.next refusal badCol) := by
    apply inputs_of_agrees a1
    simp [commonEnv,LexState.values,leadEnv,leadEnv,rangeEnv,cursorEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have ready1 : Ready a p s count depth l.next refusal badCol := initial_ready scanned
    (e1.1.trans frame) (e1.2.1.trans callers)
    ((before.restrict (smaller := []) (by simp)).trans
      (by simpa only [frame] using local1.restrict (smaller := []) (by simp))) common1
  obtain ⟨r,v,h2,g2,e2,f2,pair2,k2,j2,a2,b2,local2,variantLocal2⟩ := RootScalarLocal.block (stage := .recovery base) (target := .recovery base) a
    {p with todo := .stmt (.seq Recovery.restoreCursor copyLoop) :: c.todo} {q with todo := .stmt (.seq Refusal.restoreCursor CopyCode.loop) :: d.todo}
    Recovery.restoreRange Refusal.restoreRange (leadEnv a s old count depth l.next refusal badCol) (Scalar.leadV a s old count depth l.next refusal badCol) (rangeEnv a s old count depth l.next refusal badCol) (Scalar.rangeV a s old count depth l.next refusal badCol)
    Scalar.readonly (by
      intro name member
      simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
        first | exact Or.inl ⟨_,rfl,rfl⟩ | exact Or.inr ⟨by simp [Scalar.readonly],by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]⟩) Scalar.params
    (Split.live_todo ready1.live _) (AttributeStep.pair_todo pair1 _ _) (Split.live_todo target1 _)
    a1 b1
    (Scalar.rangeF a s old count depth l.next refusal badCol) (Scalar.range a s old count depth l.next refusal badCol)
  have target2 := Split.live_after (Split.live_todo target1 _) f2
  have common2 : Inputs r (commonEnv a s count count depth l.next refusal badCol) := by
    apply inputs_of_agrees a2
    simp [commonEnv,LexState.values,rangeEnv,leadEnv,rangeEnv,cursorEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have ready2 := ready1.local e2.1 e2.2.1 local2 common2
  obtain ⟨m,n,h3,g3,e3,f3,pair3,k3,j3,a3,b3,local3,variantLocal3⟩ := RootScalarLocal.block (stage := .recovery base) (target := .recovery base) a
    {r with todo := .stmt copyLoop :: c.todo} {v with todo := .stmt CopyCode.loop :: d.todo}
    Recovery.restoreCursor Refusal.restoreCursor (rangeEnv a s old count depth l.next refusal badCol) (Scalar.rangeV a s old count depth l.next refusal badCol) (cursorEnv a s old count depth l.next refusal badCol) (Scalar.cursorV a s old count depth l.next refusal badCol)
    Scalar.readonly (by
      intro name member
      simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
        first | exact Or.inl ⟨_,rfl,rfl⟩ | exact Or.inr ⟨by simp [Scalar.readonly],by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]⟩) Scalar.params
    (Split.live_todo ready2.live _) (AttributeStep.pair_todo pair2 _ _) (Split.live_todo target2 _)
    a2 b2
    (Scalar.cursorF a s old count depth l.next refusal badCol) (Scalar.cursor a s old count depth l.next refusal badCol)
  have target3 := Split.live_after (Split.live_todo target2 _) f3
  have common3 : Inputs m (commonEnv a s count count depth l.next refusal badCol) := by
    apply inputs_of_agrees a3
    simp [commonEnv,LexState.values,cursorEnv,leadEnv,rangeEnv,cursorEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have ready3 := ready2.local e3.1 e3.2.1 local3 common3
  have headerF : Inputs m (CopyControl.headerEnv 0 count) := by
    apply inputs_of_agrees a3
    simp [CopyControl.headerEnv,cursorEnv,rangeEnv,leadEnv,commonEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have headerV : Inputs n (RestoreControl.headerV 0 count) := by
    apply inputs_of_agrees b3
    simp [RestoreControl.headerV,Scalar.cursorV,Scalar.rangeV,Scalar.leadV,commonEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  obtain ⟨t,u,h4,⟨g4⟩,e4,f4,pair4,ready4,stack4,k4,j4,tail4⟩ := RestoreLoop.replay a
    {m with todo := c.todo} {n with todo := d.todo} count (ready3.todo _) (Split.live_todo target3 _)
    (AttributeStep.pair_todo pair3 _ _) headerF headerV
  have allF : Checked lexerS3 a Recovery.restoreSetup c .normal [] t := by
    rw [Recovery.restore_shape]
    exact checked_seq h1 (checked_seq h2 (checked_seq h3 h4))
  have cursorLoop := RootPairedBlocks.variant_seq {v with todo := d.todo} n u Refusal.restoreCursor CopyCode.loop g3
    (CallLockstep.effect_bytes (f3.weaken (fun _ h => h.elim))) g4
  have rangeLoop := RootPairedBlocks.variant_seq {q with todo := d.todo} v u Refusal.restoreRange
    (.seq Refusal.restoreCursor CopyCode.loop) g2
    (CallLockstep.effect_bytes (f2.weaken (fun _ h => h.elim))) cursorLoop
  have whole := RootPairedBlocks.variant_seq d q u Refusal.restoreLead
    (.seq Refusal.restoreRange (.seq Refusal.restoreCursor CopyCode.loop)) g1
    (CallLockstep.effect_bytes (f1.weaken (fun _ h => h.elim))) rangeLoop
  rw [←setup_shape] at whole
  exact ⟨t,u,allF,⟨whole⟩,
    ((e1.trans (e2.trans e3)).weaken (fun _ h => h.elim)).trans e4,
    ((f1.trans (f2.trans f3)).weaken (fun _ h => h.elim)).trans f4,
    pair4,ready4,stack4,tail4⟩

#print axioms restore_replay
end SInline.RootRefusal
