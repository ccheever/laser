import Validator.Showcase.LexerCore.ScanQuotedColor.Choices
import Validator.Showcase.LexerCore.ScanQuotedColor.TemplateArm

/-!
[inferred] Complete backtick routing through scratch-paid template execution and commit/refusal.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual template route to the shared outer-loop boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
open Hoare.CoreRules Scan Quoted
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

theorem template_step (a : EntryInput) (helpers : HelperSummaries a) (commit : CommitCorrect a) :
    RoutingCorrect a (fun byte => byte = 96) := by
  intro c initial current start finish cursor available rest ready byteEq
  obtain ⟨r,prefixPath,liveR,invR,heldR,todoR⟩ := Quoted.prefix_route a c initial current
    start finish cursor available 96 rest ready (Or.inr (Or.inl rfl)) byteEq
  have byteR : Inputs r [("c@1484",u8 96)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldR ("c@1484",u8 96) (by simp [Held])
  obtain ⟨q,pq,liveQ,invQ,effQ,localQ,agreeQ,todoQ⟩ := Quoted.enter_test
    (conditionCode := testExpr quoteChoice) (flag := false) a r initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveR invR byteR (quote_choice_run (byte := 96)) (by rfl)
    (by rw [←quote_shape]; exact todoR)
  have heldQ : Held q 96 cursor finish initial.base := held_of_local heldR effQ.1 localQ
  have byteQ : Inputs q [("c@1484",u8 96)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldQ ("c@1484",u8 96) (by simp [Held])
  obtain ⟨s,ps,liveS,invS,effS,localS,agreeS,todoS⟩ := Quoted.enter_test
    (conditionCode := testExpr templateChoice) (flag := true) a q initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveQ invQ byteQ (template_choice_run (byte := 96)) (by rfl)
    (by rw [←template_shape]; exact todoQ)
  have heldS : Held s 96 cursor finish initial.base := held_of_local heldQ effS.1 localS
  let base := {s with todo := commitTasks (marker finish cursor rest)}
  obtain ⟨t,exit,values,next,arm,path,liveT,invT,heldT,result,normalTodo⟩ :=
    template_arm_checked a helpers base initial current start finish cursor available 96
      (Split.live_todo liveS _) invS heldS ready.2.2.2.2.2.1
  have armPath : Path a initial start finish s t := by
    have shape : s.todo = .stmt templateArm :: commitTasks (marker finish cursor rest) := todoS
    simpa only [base,Split.restore_todo shape] using path
  obtain ⟨u,tail,done⟩ := finish_route commit invS ready.2.2.1.1 ready.2.2.2.1 armPath liveT invT heldT
    arm (by decide : 4 ≤ 41) result normalTodo
  exact ⟨u,prefixPath.trans (pq.trans (ps.trans tail)),done⟩

#print axioms template_step
end Validator.Showcase.FragmentV1.Lexer.ScanSplit
