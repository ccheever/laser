import SInline.RootNewlineCode
import SInline.RootAttributeStep
import SInline.RootEmitPair
import SInline.RootPairedBlocks
import S4Shape.V2.RootJoint.CallsEmitFamilies

-- @ref LLP 0002.003#118-s4-the-route — replay the guarded newline arguments and exact literal emit call while preserving the charged source stack.
namespace SInline.RootNewlineYes
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Sites S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.Structural S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (a : EntryInput) (c d : Config) (s : LexState) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 then 1 else 0)) :
    ∃ t u, Nonempty (FrozenEmit.SourcePrefix (rootWrites a) {c with todo := .stmt newlineYes :: c.todo} t) ∧
      Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt RootNewlineCode.yes :: d.todo} u) ∧
      Current a t (Structural.emitted s) count ∧ IndentStack a t a.scratch count paid ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ KeepRest c t ∧ KeepRest d u ∧ t.todo = c.todo ∧ u.todo = d.todo ∧ LiveFrame inlineRoot u := by
  have inputBound : a.n ≤ 16777214 := current.1.1.1.1
  have inputsF : Inputs c (nlEnv0 s.base finish) := by
    intro nv member
    simp only [nlEnv0,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact finishRead _ (by simp)
    · exact current.2.2.2.2.1 _ (by simp [LexState.values])
  have inputsV : Inputs d (nlEnv0 s.base finish) := by
    intro nv member
    have named : nv.1 ∈ Stages.readNames (.recovery base) := by
      simp only [nlEnv0,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> simp [Stages.readNames,Stages.coreNames,Stages.lineNames]
    exact ProjectionObservations.plain_reads _ _ _ nv.1 _ ((pair.reads nv.1 named).symm.trans (inputsF nv member))
  obtain ⟨p,q,firstF,firstV,effect1F,effect1V,pair1,keep1F,keep1V,agree1F,agree1V⟩ := RootAttributeStep.pure a
    {c with todo := .stmt (right newlineYes) :: c.todo} {d with todo := .stmt (right RootNewlineCode.yes) :: d.todo}
    nlArgs RootNewlineCode.args _ _ _ _ (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    inputsF inputsV (nl_args_exec s.base finish) (RootNewlineCode.args_exec (nlEnv0 s.base finish))
  have inputs1F : Inputs p (nlEnv1 s.base finish) := inputs_of_agrees agree1F (by
    simp [nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  have inputs1V : Inputs q (nlEnv0 s.base finish) := inputs_of_agrees agree1V (by
    simp [nlEnv0,Symbolic.read,Option.toExcept])
  have target1 := Split.live_after (Split.live_todo liveV _) effect1V
  have live1 := Split.live_after (Split.live_todo current.2.1 _) effect1F
  obtain ⟨r,v,secondF,secondV,effect2F,effect2V,pair2,keep2F,keep2V,agree2F,agree2V⟩ := RootAttributeStep.pure a
    {p with todo := .stmt (right (right newlineYes)) :: c.todo} {q with todo := .stmt (right (right RootNewlineCode.yes)) :: d.todo}
    nlSub RootNewlineCode.sub _ _ _ _ (Split.live_todo live1 _) (AttributeStep.pair_todo pair1 _ _) (Split.live_todo target1 _)
    inputs1F inputs1V (nl_sub_exec s.base finish ordered (by omega)) (RootNewlineCode.sub_exec s.base finish ordered (by omega))
  have inputs2F : Inputs r (nlEnv2 s.base finish) := inputs_of_agrees agree2F (by
    simp [nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  have inputs2V : Inputs v (nlEnv0 s.base finish) := inputs_of_agrees agree2V (by
    simp [nlEnv0,Symbolic.read,Option.toExcept])
  have target2 := Split.live_after (Split.live_todo target1 _) effect2V
  have live2 := Split.live_after (Split.live_todo live1 _) effect2F
  obtain ⟨k,w,thirdF,thirdV,effect3F,effect3V,pair3,keep3F,keep3V,agree3F,agree3V⟩ := RootAttributeStep.pure a
    {r with todo := .stmt (right (right (right newlineYes))) :: c.todo}
    {v with todo := .stmt (right (right (right RootNewlineCode.yes))) :: d.todo}
    nlGuard RootNewlineCode.guard _ _ _ _ (Split.live_todo live2 _) (AttributeStep.pair_todo pair2 _ _) (Split.live_todo target2 _)
    inputs2F inputs2V (nl_guard_exec s.base finish (by omega)) (RootNewlineCode.guard_exec s.base finish ordered (by omega))
  have inputs3F : Inputs k (nlEnv2 s.base finish) := inputs_of_agrees agree3F (by
    simp [nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  have inputs3V : Inputs w (nlEnv0 s.base finish) := inputs_of_agrees agree3V (by
    simp [nlEnv0,Symbolic.read,Option.toExcept])
  have target3 := Split.live_after (Split.live_todo target2 _) effect3V
  have live3 := Split.live_after (Split.live_todo live2 _) effect3F
  obtain ⟨m,n,fourthF,fourthV,effect4F,effect4V,pair4,keep4F,keep4V,agree4F,agree4V⟩ := RootAttributeStep.pure a
    {k with todo := .stmt nlCall :: c.todo} {w with todo := .stmt RootNewlineCode.call :: d.todo}
    nlCol RootNewlineCode.col _ _ _ _ (Split.live_todo live3 _) (AttributeStep.pair_todo pair3 _ _) (Split.live_todo target3 _)
    inputs3F inputs3V (nl_col_exec s.base finish) (RootNewlineCode.col_exec (nlEnv0 s.base finish))
  have target4 := Split.live_after (Split.live_todo target3 _) effect4V
  have pureEffect : Effect LaserFragment.fn_935 c m (fun _ => False) := effect1F.trans (effect2F.trans (effect3F.trans effect4F))
  have pureKeepF : Keeps keep c m := keep1F.trans (keep2F.trans (keep3F.trans keep4F))
  have pureKeepV : Keeps keep d n := keep1V.trans (keep2V.trans (keep3V.trans keep4V))
  have pureImmutable := immutable_trans firstF.immutable
    (immutable_trans secondF.immutable (immutable_trans thirdF.immutable fourthF.immutable))
  have currentM := current_after_attrs current (pureEffect.weaken (fun _ impossible => impossible.elim)) pureImmutable pureKeepF
  have stackM := stack_after_attrs current.1 (pureEffect.weaken (fun _ impossible => impossible.elim)) stack
  have arguments : Inputs m [("$callArgument311",u32 6),("$callArgument312",u64 finish),
      ("$callArgument313",u64 finish),("$callArgument318",u64 (finish-s.base+1))] := inputs_of_agrees agree4F (by
    simp [nlEnv4,nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  have evalEnd : eval n.frame n.state (.local "end@5725") = .ok (u64 finish) := by
    apply Symbolic.eval_sound agree4V (Symbolic.noLengths_sound _ _)
    simp [Symbolic.eval,Symbolic.read,nlEnv0,Option.toExcept]
  have evalCol := Symbolic.eval_sound agree4V (Symbolic.noLengths_sound _ _) _ _
    (RootNewlineCode.column_eval s.base finish ordered (by omega))
  have bounds : EmitBounds a s 6 finish finish (finish-s.base+1) (if s.nref = 0 then 1 else 0) :=
    ⟨inputBound,current.1.1.1.2.2.1,current.2.2.2.1,credit,by omega,by omega,finishBound,
      by omega,by omega,fun zero => by simp [zero]⟩
  have stateV : Inputs n (s.values "s@5117") := RootRead.inputs
    (CallsEmitFamilies.state_inputs currentM pair4 (by
      intro name member; exact List.mem_append_left _ (List.mem_append_left _ member)))
  obtain ⟨t,u,calledF,calledV,after,paired,callEffect,variantEffect,keepF,keepV,tailF,tailV⟩ :=
    SInline.RootEmitPair.call emit04 emit04Certificate emit04_arguments rfl a m n s count currentM pair4 target4
      "$callArgument311" "$callArgument312" "$callArgument313" "$callArgument318" ⟨"lexer.lsr",315,9,[]⟩
      6 finish finish (finish-s.base+1) _ bounds stateV arguments rfl evalEnd evalEnd evalCol
      (by rw [←nlCall_shape]; exact normal_todo fourthF)
      (by rw [←RootNewlineCode.call_shape]; exact normal_todo fourthV)
  have callKeepF : KeepRest m t := fun name member other => keepF name other
  have originalNames : ∀ name ∈ keep, name ∈ S4Shape.V2.shapeRoot.locals.map (·.name) := by decide +kernel
  have callKeepV : KeepRest n u := fun name member other => keepV name (originalNames name member) other
  have actualCallF : FrozenEmit.SourcePrefix (rootWrites a) {m with todo := .stmt nlCall :: c.todo} t := by
    have p : FrozenEmit.SourcePrefix (rootWrites a) m t :=
      ⟨calledF.count,calledF.steps,CallLockstep.effect_bytes calledF.effect⟩
    simpa only [Split.restore_todo (normal_todo fourthF)] using p
  have actualCallV : RootPath.Prefix (rootWrites a) {n with todo := .stmt RootNewlineCode.call :: d.todo} u := by
    have p : RootPath.Prefix (rootWrites a) n u :=
      ⟨calledV.count,calledV.steps,CallLockstep.effect_bytes variantEffect⟩
    simpa only [Split.restore_todo (normal_todo fourthV)] using p
  have source4 := PairedBlocks.source_seq {k with todo := c.todo} m t nlCol nlCall fourthF
    (CallLockstep.effect_bytes (effect4F.weaken (fun _ h => h.elim))) actualCallF
  have source3 := PairedBlocks.source_seq {r with todo := c.todo} k t nlGuard (right (right (right newlineYes))) thirdF
    (CallLockstep.effect_bytes (effect3F.weaken (fun _ h => h.elim))) source4
  have source2 := PairedBlocks.source_seq {p with todo := c.todo} r t nlSub (right (right newlineYes)) secondF
    (CallLockstep.effect_bytes (effect2F.weaken (fun _ h => h.elim))) source3
  have source1 := PairedBlocks.source_seq c p t nlArgs (right newlineYes) firstF
    (CallLockstep.effect_bytes (effect1F.weaken (fun _ h => h.elim))) source2
  have variant4 := RootPairedBlocks.variant_seq {w with todo := d.todo} n u RootNewlineCode.col RootNewlineCode.call fourthV
    (CallLockstep.effect_bytes (effect4V.weaken (fun _ h => h.elim))) actualCallV
  have variant3 := RootPairedBlocks.variant_seq {v with todo := d.todo} w u RootNewlineCode.guard (right (right (right RootNewlineCode.yes))) thirdV
    (CallLockstep.effect_bytes (effect3V.weaken (fun _ h => h.elim))) variant4
  have variant2 := RootPairedBlocks.variant_seq {q with todo := d.todo} v u RootNewlineCode.sub (right (right RootNewlineCode.yes)) secondV
    (CallLockstep.effect_bytes (effect2V.weaken (fun _ h => h.elim))) variant3
  have variant1 := RootPairedBlocks.variant_seq d q u RootNewlineCode.args (right RootNewlineCode.yes) firstV
    (CallLockstep.effect_bytes (effect1V.weaken (fun _ h => h.elim))) variant2
  have stackAfter := stack_after_token currentM.1 callEffect after.2.2.2.2.2.1.1 stackM
  exact ⟨t,u,⟨source1⟩,⟨variant1⟩,after,stackAfter,paired,pureKeepF.rest.trans callKeepF,pureKeepV.rest.trans callKeepV,tailF,tailV,Split.live_after target4 variantEffect⟩

#print axioms replay
end SInline.RootNewlineYes
