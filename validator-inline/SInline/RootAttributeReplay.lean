import SInline.RootAttributeSetup
import S4Shape.V2.RootMemory.AttributeCondition

-- @ref LLP 0002.003#118-s4-the-route — close the whole paired attribute conditional, including its concrete setup and all stores.
namespace SInline.RootAttributeReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem replay (a : EntryInput) (c d : Config) (count first second : Nat) (cap : count ≤ 5793)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (countRead : Inputs c (setupEnv0 count))
    (inputs : Inputs c [("s@5117.first",u32 first),("s@5117.second",u32 second)]) :
    ∃ t u, Checked lexerS3 a attributes c .normal [] t ∧
      Nonempty (RootPath.Prefix (AttrWrites a) {d with todo := .stmt AttributeCode.attributes :: d.todo} u) ∧
      Effect LaserFragment.fn_935 c t (AttrWrites a) ∧ Effect inlineRoot d u (AttrWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧ u.todo = d.todo := by
  obtain ⟨env,execF,testF⟩ := AttributeCondition.frozen_condition_exec first second
  let flag := decide (BitVec.ofNat 32 first ≠ 1 ∨ BitVec.ofNat 32 second ≠ 33)
  have inputsV : Inputs d [("s@5117.first",u32 first),("s@5117.second",u32 second)] := by
    intro nv member
    have name : nv.1 ∈ Stages.readNames (.recovery base) := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> simp [Stages.readNames,Stages.coreNames]
    exact ProjectionObservations.plain_reads _ _ _ nv.1 _ ((pair.reads nv.1 name).symm.trans (inputs nv member))
  obtain ⟨p,q,preparedF,preparedV,effectF,effectV,paired,keepF,keepV,agreeF,agreeV⟩ := RootAttributeStep.pure a
    {c with todo := .branch attrCond attrYes .skip :: c.todo}
    {d with todo := .branch AttributeCode.condition AttributeCode.yes .skip :: d.todo}
    attrPrep AttributeCode.preparation _ _ _ _ (Split.live_todo live _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    inputs inputsV execF (AttributeCondition.literal_preparation first second)
  have testedF : evalBool p.frame p.state attrCond = .ok flag := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeF (Symbolic.noLengths_sound _ _) _ _ testF]
    rfl
  have testedV : evalBool q.frame q.state AttributeCode.condition = .ok flag := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeV (Symbolic.noLengths_sound _ _) _ _ (AttributeCondition.literal_condition first second)]
    rfl
  have qLive := Split.live_after (Split.live_todo liveV _) effectV
  have pLive := Split.live_after (Split.live_todo live _) effectF
  have pBuffers := root_buffers_after buffers effectF.1 effectF.2.2.2.2.2.1 preparedF.immutable
  have pCount : Inputs p (setupEnv0 count) := by
    intro nv member
    have equal : nv = ("count@5214",u64 count) := by simpa [setupEnv0] using member
    subst nv
    exact (keepF _ (by simp [keep])).trans (countRead _ (by simp [setupEnv0]))
  have qCount : Inputs q (setupEnv0 count) := by
    intro nv member
    have equal : nv = ("count@5214",u64 count) := by simpa [setupEnv0] using member
    subst nv
    have same := paired.reads "count@5214" (by simp [Stages.readNames,Stages.coreNames])
    exact ProjectionObservations.plain_reads _ _ _ "count@5214" _ (same.symm.trans (pCount ("count@5214",u64 count) (by simp [setupEnv0])))
  have branch : ∃ t u,
      Checked lexerS3 a (if flag then attrYes else .skip) {p with todo := c.todo} .normal [] t ∧
      Nonempty (RootPath.Prefix (AttrWrites a)
        {q with todo := .stmt (if flag then AttributeCode.yes else .skip) :: d.todo} u) ∧
      Effect LaserFragment.fn_935 p t (AttrWrites a) ∧ Effect inlineRoot q u (AttrWrites a) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep p t ∧ Keeps keep q u ∧ u.todo = d.todo := by
    cases value : flag
    · refine ⟨{p with todo := c.todo},{q with todo := d.todo},?_,?_,?_,?_,AttributeStep.pair_todo paired _ _,?_,?_,rfl⟩
      · simpa [value] using checked_skip lexerS3 a {p with todo := c.todo}
      · exact ⟨⟨1,by exact .single rfl,.refl _ _⟩⟩
      · exact Split.effect_refl (Split.live_todo pLive c.todo)
      · exact Split.effect_refl (Split.live_todo qLive d.todo)
      · exact Keeps.refl keep p
      · exact Keeps.refl keep q
    · obtain ⟨t,u,hf,hv,ef,ev,p,kf,kv,tail⟩ := RootAttributeSetup.replay a {p with todo := c.todo} {q with todo := d.todo}
        count cap (Split.live_todo pLive _) pBuffers (Split.live_todo qLive _) (AttributeStep.pair_todo paired _ _) pCount qCount
      exact ⟨t,u,by simpa only [value,ite_true] using hf,hv,ef,ev,p,kf,kv,tail⟩
  obtain ⟨t,u,branchF,⟨branchV⟩,branchEffectF,branchEffectV,after,branchKeepF,branchKeepV,tailV⟩ := branch
  have qTodo : q.todo = .branch AttributeCode.condition AttributeCode.yes .skip :: d.todo := normal_todo preparedV
  have selected : step inlineProgram q = .next
      {q with todo := .stmt (if flag then AttributeCode.yes else .skip) :: d.todo} := by
    simp only [step,perform,qTodo,testedV]
    rfl
  have before : RootPath.Prefix (AttrWrites a)
      {d with todo := .stmt AttributeCode.attributes :: d.todo}
      {q with todo := .stmt (if flag then AttributeCode.yes else .skip) :: d.todo} := by
    refine ⟨preparedV.count+2,?_,CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
    rw [AttributeCode.attributes_shape]
    exact (Steps.cons rfl preparedV.segment.path).trans (.single selected)
  exact ⟨t,u,by rw [attributes_shape]; exact checked_ite attrCond preparedF testedF branchF,
    ⟨before.trans branchV⟩,(effectF.weaken (fun _ h => h.elim)).trans branchEffectF,
    (effectV.weaken (fun _ h => h.elim)).trans branchEffectV,after,
    keepF.trans branchKeepF,keepV.trans branchKeepV,tailV⟩

#print axioms replay
end SInline.RootAttributeReplay
