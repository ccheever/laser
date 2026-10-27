import SInline.RootPopHeader
import SInline.CoreReadRewrite
import S4Shape.V2.RootJoint.PopBody

-- @ref LLP 0002.003#118-s4-the-route — both pop bodies read the same public attribute and decrement the same shared count.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Pop RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem iteration (a : EntryInput) (c d : Config) (count popped paid : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid) (pair : Stages.StatePair a (.afterSnapshot base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Inputs c (popEnv count popped)) (inputsV : Inputs d (popEnv count popped))
    (nonroot : 2 ≤ count) (poppedBound : popped ≤ 5793) :
    ∃ t u,
      Path a {c with todo := .stmt popBody :: c.todo} t ∧
      RootTrace a inlineRoot (rootWrites a) [] {d with todo := .stmt body :: d.todo} u ∧
      Stages.StatePair a (.afterSnapshot base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      ReadEffect popProtected c.frame c.state t.state ∧ ReadEffect popProtected d.frame d.state u.state ∧
      Inputs t [("count@5214",u64 (count-1)),("popped@7117",u64 (popped+1)),
        ("only_attributes@7150",.bool (levelAttribute a c (count-1)))] ∧
      Inputs u [("count@5214",u64 (count-1)),("popped@7117",u64 (popped+1)),
        ("only_attributes@7150",.bool (levelAttribute a c (count-1)))] ∧
      IndentStack a t a.scratch (count-1) paid ∧ t.todo=c.todo ∧ u.todo=d.todo := by
  obtain ⟨t,pathF,tailF,frameF,callersF,effectF,updatedF,shorter⟩ := pop_iteration a
    {c with todo := .stmt popBody :: c.todo} c.todo count popped paid (Split.live_todo live _)
    buffers stack rfl inputsF nonroot poppedBound
  have params : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ popProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; simp [LaserFragment.fn_935,paramNames,popProtected,tabProtected]
  obtain ⟨u,pathV,tailV,frameV,callersV,effectV,agreeV⟩ := variant_read_path a
    {d with todo := .stmt body :: d.todo} body d.todo (Split.live_todo liveV _) rfl
    (agrees_of_inputs inputsV) params (variant_level_lengths buffers (AttributeStep.pair_todo pair c.todo (.stmt body :: d.todo)))
    (variant_attribute_fetch buffers (AttributeStep.pair_todo pair c.todo (.stmt body :: d.todo)) stack rfl)
    (CoreReadRewrite.extend S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ _ (body_execV count popped (levelAttribute a c (count-1)) nonroot stack.2.1 poppedBound))
  have updatedV : Inputs u [("count@5214",u64 (count-1)),("popped@7117",u64 (popped+1)),
      ("only_attributes@7150",.bool (levelAttribute a c (count-1)))] := by
    apply inputs_of_agrees agreeV
    simp [afterV,Symbolic.read,Option.toExcept]
  have paired := paired_reads (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) pathF pathV effectF effectV
    ((updatedF ("count@5214",u64 (count-1)) (by simp)).trans
      (updatedV ("count@5214",u64 (count-1)) (by simp)).symm)
  exact ⟨t,u,pathF,pathV,paired,effectF,effectV,updatedF,updatedV,shorter,tailF,tailV⟩

#print axioms iteration
end SInline.RootIndentation.Pop
