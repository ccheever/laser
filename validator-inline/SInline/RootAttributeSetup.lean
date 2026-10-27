import SInline.RootAttributeLoop
import SInline.RootPairedBlocks

-- @ref LLP 0002.003#118-s4-the-route — execute each quoted setup group and compose the paired attribute-clear loop.
namespace SInline.RootAttributeSetup
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (a : EntryInput) (c d : Config) (count : Nat) (cap : count ≤ 5793)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputsF : Inputs c (setupEnv0 count)) (inputsV : Inputs d (setupEnv0 count)) :
    ∃ t u, Checked lexerS3 a attrYes c .normal [] t ∧
      Nonempty (RootPath.Prefix (AttrWrites a) {d with todo := .stmt AttributeCode.yes :: d.todo} u) ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Effect inlineRoot d u (AttrWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧ u.todo = d.todo := by
  obtain ⟨p,q,firstF,firstV,effect1F,effect1V,pair1,keep1F,keep1V,agree1F,agree1V⟩ := RootAttributeStep.pure a
    {c with todo := .stmt (right attrYes) :: c.todo} {d with todo := .stmt (right AttributeCode.yes) :: d.todo}
    (left attrYes) (left AttributeCode.yes) _ _ _ _ (Split.live_todo live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    inputsF inputsV (setup1_exec count) (AttributeCode.setup1_exec count)
  have target1 := Split.live_after (Split.live_todo liveV _) effect1V
  have live1 := Split.live_after (Split.live_todo live _) effect1F
  have buffers1 := root_buffers_after buffers effect1F.1 effect1F.2.2.2.2.2.1 firstF.immutable
  have inputs1F : Inputs p (setupEnv1 count) := inputs_of_agrees agree1F (by
    simp [setupEnv1,setupEnv0,Symbolic.read,Option.toExcept])
  have inputs1V : Inputs q (AttributeCode.setupEnv1 count) := inputs_of_agrees agree1V (by
    simp [AttributeCode.setupEnv1,setupEnv0,Symbolic.read,Option.toExcept])
  obtain ⟨r,v,secondF,secondV,effect2F,effect2V,pair2,keep2F,keep2V,agree2F,agree2V⟩ := RootAttributeStep.pure a
    {p with todo := .stmt (right (right attrYes)) :: c.todo}
    {q with todo := .stmt (right (right AttributeCode.yes)) :: d.todo}
    (left (right attrYes)) (left (right AttributeCode.yes)) _ _ _ _
    (Split.live_todo live1 _) (AttributeStep.pair_todo pair1 _ _) (Split.live_todo target1 _) inputs1F inputs1V
    (setup2_exec count) (AttributeCode.setup2_exec count)
  have target2 := Split.live_after (Split.live_todo target1 _) effect2V
  have live2 := Split.live_after (Split.live_todo live1 _) effect2F
  have buffers2 := root_buffers_after buffers1 effect2F.1 effect2F.2.2.2.2.2.1 secondF.immutable
  have inputs2F : Inputs r (setupEnv2 count) := inputs_of_agrees agree2F (by
    simp [setupEnv2,setupEnv1,setupEnv0,Symbolic.read,Option.toExcept])
  have inputs2V : Inputs v (AttributeCode.setupEnv2 count) := inputs_of_agrees agree2V (by
    simp [AttributeCode.setupEnv2,AttributeCode.setupEnv1,setupEnv0,Symbolic.read,Option.toExcept])
  obtain ⟨k,w,thirdF,thirdV,effect3F,effect3V,pair3,keep3F,keep3V,agree3F,agree3V⟩ := RootAttributeStep.pure a
    {r with todo := .stmt attrLoop :: c.todo} {v with todo := .stmt AttributeCode.loop :: d.todo}
    (left (right (right attrYes))) (left (right (right AttributeCode.yes))) _ _ _ _
    (Split.live_todo live2 _) (AttributeStep.pair_todo pair2 _ _) (Split.live_todo target2 _) inputs2F inputs2V
    (setup3_exec count) (AttributeCode.setup3_exec count)
  have target3 := Split.live_after (Split.live_todo target2 _) effect3V
  have live3 := Split.live_after (Split.live_todo live2 _) effect3F
  have buffers3 := root_buffers_after buffers2 effect3F.1 effect3F.2.2.2.2.2.1 thirdF.immutable
  have inputs3F : Inputs k (Structural.headerEnv 0 count) := inputs_of_agrees agree3F (by
    simp [Structural.headerEnv,setupEnv3,setupEnv2,setupEnv1,setupEnv0,Symbolic.read,Option.toExcept])
  have inputs3V : Inputs w (AttributeCode.headerEnv 0 count) := inputs_of_agrees agree3V (by
    simp [AttributeCode.headerEnv,AttributeCode.setupEnv3,AttributeCode.setupEnv2,AttributeCode.setupEnv1,setupEnv0,
      Symbolic.read,Option.toExcept])
  obtain ⟨t,u,loopF,⟨loopV⟩,effect4F,effect4V,after,keep4F,keep4V,tailV⟩ := RootAttributeLoop.replay a
    {k with todo := c.todo} {w with todo := d.todo} count cap (Split.live_todo live3 _) buffers3 (Split.live_todo target3 _)
    (AttributeStep.pair_todo pair3 _ _) inputs3F inputs3V
  have checked := checked_seq firstF (checked_seq secondF (checked_seq thirdF loopF))
  have prefix3 := RootPairedBlocks.variant_seq {v with todo := d.todo} w u
    (left (right (right AttributeCode.yes))) AttributeCode.loop thirdV
    (CallLockstep.effect_bytes (effect3V.weaken (fun _ impossible => impossible.elim))) loopV
  have prefix2 := RootPairedBlocks.variant_seq {q with todo := d.todo} v u
    (left (right AttributeCode.yes)) (right (right AttributeCode.yes)) secondV
    (CallLockstep.effect_bytes (effect2V.weaken (fun _ impossible => impossible.elim))) prefix3
  have prefix1 := RootPairedBlocks.variant_seq d q u (left AttributeCode.yes) (right AttributeCode.yes) firstV
    (CallLockstep.effect_bytes (effect1V.weaken (fun _ impossible => impossible.elim))) prefix2
  exact ⟨t,u,by rw [attrYes_shape]; exact checked,⟨prefix1⟩,
    (effect1F.weaken (fun _ h => h.elim)).trans ((effect2F.weaken (fun _ h => h.elim)).trans
      ((effect3F.weaken (fun _ h => h.elim)).trans effect4F)),
    (effect1V.weaken (fun _ h => h.elim)).trans ((effect2V.weaken (fun _ h => h.elim)).trans
      ((effect3V.weaken (fun _ h => h.elim)).trans effect4V)),after,
    keep1F.trans (keep2F.trans (keep3F.trans keep4F)),keep1V.trans (keep2V.trans (keep3V.trans keep4V)),tailV⟩

#print axioms replay
end SInline.RootAttributeSetup
