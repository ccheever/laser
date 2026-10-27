import SInline.RootPopReadPair
import SInline.CoreReadRewrite
import S4Shape.V2.RootJoint.PopBody

-- @ref LLP 0002.003#118-s4-the-route — admit both real pop headers and pair the initialized top preparations.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Pop RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem header (a : EntryInput) (c d : Config) (count popped indent saved paid : Nat) (flag : Bool)
    (previous : Option (List Nat)) (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid) (pair : Stages.StatePair a (.afterSnapshot base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Inputs c (popTestEnv count popped indent saved flag))
    (inputsV : Inputs d (popTestEnv count popped indent saved flag))
    (within : count ≤ saved) (savedBound : saved ≤ 5793) (indent64 : indent < 2^64) :
    ∃ t u,
      Path a {c with todo := .loopHead popPrep popCondition popAnnotation popBody previous :: c.todo} t ∧
      RootTrace a inlineRoot (rootWrites a) [] {d with todo := .loopHead prep test ann body previous :: d.todo} u ∧
      Stages.StatePair a (.afterSnapshot base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      ReadEffect popProtected c.frame c.state t.state ∧ ReadEffect popProtected d.frame d.state u.state ∧
      Inputs t (popTestEnv count popped indent saved flag) ∧ Inputs u (popTestEnv count popped indent saved flag) ∧
      evalBool t.frame t.state popCondition = .ok (decide (indent < levelIndent c a.scratch (count-1))) ∧
      evalBool u.frame u.state test = .ok (decide (indent < levelIndent c a.scratch (count-1))) ∧
      t.todo = .loopTest popPrep popCondition popAnnotation popBody previous :: c.todo ∧
      u.todo = .loopTest prep test ann body previous :: d.todo := by
  obtain ⟨t,pathF,tailF,frameF,callersF,effectF,agreeF,conditionF⟩ := pop_header_prepare a
    {c with todo := .loopHead popPrep popCondition popAnnotation popBody previous :: c.todo}
    c.todo count popped indent saved paid flag previous (Split.live_todo live _) buffers stack inputsF
    within savedBound indent64 rfl
  let startV := {d with todo := .loopHead prep test ann body previous :: d.todo}
  let midV := {d with todo := .stmt prep :: .loopTest prep test ann body previous :: d.todo}
  have firstV : step inlineProgram startV = .next midV :=
    step_loopHead inlineProgram d (prep := prep) (cond := test) (body := body) (previous := previous)
      (invariantsV inputsV stack.1 within savedBound)
  have params : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ popProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; simp [LaserFragment.fn_935,paramNames,popProtected,tabProtected]
  obtain ⟨u,restV,tailV,frameV,callersV,effectV,agreeV⟩ := variant_read_path a midV prep
    (.loopTest prep test ann body previous :: d.todo) (Split.live_todo liveV _) rfl
    (agrees_of_inputs inputsV) params (variant_level_lengths buffers (AttributeStep.pair_todo pair c.todo midV.todo))
    (variant_top_fetch buffers (AttributeStep.pair_todo pair c.todo midV.todo) stack rfl)
    (CoreReadRewrite.extend S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ _ (prep_execV count popped indent saved (levelIndent c a.scratch (count-1)) flag stack.1 stack.2.1))
  have pathV : RootTrace a inlineRoot (rootWrites a) [] startV u :=
    (RootTrace.todoStep a (Split.live_todo liveV _) firstV).trans restV
  have afterF : Inputs t (popTestEnv count popped indent saved flag) := by
    intro nv member; exact agreeF nv (by simp only [popPreparedEnv,List.mem_append]; exact Or.inr member)
  have afterV : Inputs u (popTestEnv count popped indent saved flag) := by
    apply inputs_of_agrees agreeV
    simp [preparedV,popTestEnv,Symbolic.read,Option.toExcept]
  have conditionV : evalBool u.frame u.state test = .ok (decide (indent < levelIndent c a.scratch (count-1))) := by
    unfold evalBool
    rw [eval_sound agreeV (Symbolic.noLengths_sound _ _) _ _
      (S4Shape.V2.RootJoint.Indentation.Pop.conditionV count popped indent saved (levelIndent c a.scratch (count-1)) flag indent64 (BitVec.isLt _))]
    rfl
  have paired := paired_reads (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) pathF pathV effectF effectV
    ((afterF ("count@5214",u64 count) (by simp [popTestEnv])).trans
      (afterV ("count@5214",u64 count) (by simp [popTestEnv])).symm)
  exact ⟨t,u,pathF,pathV,paired,effectF,effectV,afterF,afterV,conditionF,conditionV,tailF,tailV⟩

#print axioms header
end SInline.RootIndentation.Pop
