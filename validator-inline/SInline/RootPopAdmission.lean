import SInline.RootPopStep
import SInline.CoreReadRewrite
import S4Shape.V2.RootJoint.PopBody

-- @ref LLP 0002.003#118-s4-the-route — both actual pop tests check their decreasing count ranks before entering the paired bodies.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.Pop RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem admission (a : EntryInput) (c d : Config) (count popped indent saved paid : Nat) (flag : Bool)
    (previous : Option (List Nat)) (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid) (pair : Stages.StatePair a (.afterSnapshot base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (inputsF : Inputs c (popTestEnv count popped indent saved flag))
    (inputsV : Inputs d (popTestEnv count popped indent saved flag))
    (within : count ≤ saved) (savedBound : saved ≤ 5793) (indent64 : indent < 2^64)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ count < old) :
    ∃ t u,
      Path a {c with todo := .loopHead popPrep popCondition popAnnotation popBody previous :: c.todo} t ∧
      RootTrace a inlineRoot (rootWrites a) [] {d with todo := .loopHead prep test ann body previous :: d.todo} u ∧
      Stages.StatePair a (.afterSnapshot base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      ReadEffect popProtected c.frame c.state t.state ∧ ReadEffect popProtected d.frame d.state u.state ∧
      Inputs t (popTestEnv count popped indent saved flag) ∧ Inputs u (popTestEnv count popped indent saved flag) ∧
      t.todo = (if indent < levelIndent c a.scratch (count-1) then
        .stmt popBody :: .loopNext popPrep popCondition popAnnotation popBody [count] :: c.todo else c.todo) ∧
      u.todo = (if indent < levelIndent c a.scratch (count-1) then
        .stmt body :: .loopNext prep test ann body [count] :: d.todo else d.todo) := by
  obtain ⟨p,q,pathF,pathV,paired,readF,readV,pInputs,qInputs,testF,testV,pTodo,qTodo⟩ :=
    header a c d count popped indent saved paid flag previous live buffers stack pair liveV inputsF inputsV within savedBound indent64
  have pLive := Split.live_after (Split.live_todo live _) pathF.effect
  have qLive := Split.live_after (Split.live_todo liveV _) pathV.effect
  by_cases inside : indent < levelIndent c a.scratch (count-1)
  · have nextF : step lexerS3 p = .next {p with todo := .stmt popBody :: .loopNext popPrep popCondition popAnnotation popBody [count] :: c.todo} := by
      have rule := step_loopTest_true lexerS3 {p with todo := c.todo} count
        (prep := popPrep) (cond := popCondition) (ann := popAnnotation) (body := popBody) (previous := previous)
        (by simpa [inside] using testF) (pop_iteration_checks _) (pop_rank_checks _)
        (by rw [pop_annotation_shape]; rfl) (pop_rank_sign _ (Split.live_todo pLive _))
        (pop_rank_value _ count (pInputs ("count@5214",u64 count) (by simp [popTestEnv]))) (by omega) decrease
      simpa only [Split.restore_todo pTodo] using rule
    have nextV : step inlineProgram q = .next {q with todo := .stmt body :: .loopNext prep test ann body [count] :: d.todo} := by
      have rule := step_loopTest_true inlineProgram {q with todo := d.todo} count
        (prep := prep) (cond := test) (ann := ann) (body := body) (previous := previous)
        (by simpa [inside] using testV) (iterationV _) (rankChecksV _)
        (by rw [ann,ann_shape]; rfl) (rankSignV (Split.live_todo qLive _))
        (rankValueV qInputs) (by omega) decrease
      simpa only [Split.restore_todo qTodo] using rule
    exact ⟨_,_,pathF.trans (Split.Path.todoStep a pLive nextF),pathV.trans (RootTrace.todoStep a qLive nextV),
      AttributeStep.pair_todo paired _ _,readF,readV,pInputs,qInputs,by simp [inside],by simp [inside]⟩
  · have nextF : step lexerS3 p = .next {p with todo := c.todo} := by
      have rule := step_loopTest_false lexerS3 {p with todo := c.todo}
        (prep := popPrep) (cond := popCondition) (ann := popAnnotation) (body := popBody) (previous := previous)
        (by simpa [inside] using testF)
      simpa only [Split.restore_todo pTodo] using rule
    have nextV : step inlineProgram q = .next {q with todo := d.todo} := by
      have rule := step_loopTest_false inlineProgram {q with todo := d.todo}
        (prep := prep) (cond := test) (ann := ann) (body := body) (previous := previous)
        (by simpa [inside] using testV)
      simpa only [Split.restore_todo qTodo] using rule
    exact ⟨_,_,pathF.trans (Split.Path.todoStep a pLive nextF),pathV.trans (RootTrace.todoStep a qLive nextV),
      AttributeStep.pair_todo paired _ _,readF,readV,pInputs,qInputs,by simp [inside],by simp [inside]⟩

#print axioms admission
end SInline.RootIndentation.Pop
