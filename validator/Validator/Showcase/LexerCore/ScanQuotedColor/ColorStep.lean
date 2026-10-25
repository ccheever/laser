import Validator.Showcase.LexerCore.ScanQuotedColor.Choices
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorArm

/-!
[inferred] Complete color routing through hex scanning and lookahead acceptance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual color route to the shared outer-loop boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
open Hoare.CoreRules Scan Quoted
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

theorem color_step (a : EntryInput) (helpers : HelperSummaries a) (commit : CommitCorrect a) :
    RoutingCorrect a (fun byte => byte = 35) := by
  intro c initial current start finish cursor available rest ready byteEq
  obtain ⟨r,prefixPath,liveR,invR,heldR,todoR⟩ := Quoted.prefix_route a c initial current
    start finish cursor available 35 rest ready (Or.inr (Or.inr rfl)) byteEq
  have byteR : Inputs r [("c@1484",u8 35)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldR ("c@1484",u8 35) (by simp [Held])
  obtain ⟨q,pq,liveQ,invQ,effQ,localQ,agreeQ,todoQ⟩ := Quoted.enter_test
    (conditionCode := testExpr quoteChoice) (flag := false) a r initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveR invR byteR (quote_choice_run (byte := 35)) (by rfl)
    (by rw [←quote_shape]; exact todoR)
  have heldQ : Held q 35 cursor finish initial.base := held_of_local heldR effQ.1 localQ
  have byteQ : Inputs q [("c@1484",u8 35)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldQ ("c@1484",u8 35) (by simp [Held])
  obtain ⟨s,ps,liveS,invS,effS,localS,agreeS,todoS⟩ := Quoted.enter_test
    (conditionCode := testExpr templateChoice) (flag := false) a q initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveQ invQ byteQ (template_choice_run (byte := 35)) (by rfl)
    (by rw [←template_shape]; exact todoQ)
  have heldS : Held s 35 cursor finish initial.base := held_of_local heldQ effS.1 localS
  have byteS : Inputs s [("c@1484",u8 35)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldS ("c@1484",u8 35) (by simp [Held])
  obtain ⟨v,pv,liveV,invV,effV,localV,agreeV,todoV⟩ := Quoted.enter_test
    (conditionCode := testExpr colorChoice) (flag := true) a s initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveS invS byteS color_choice_run (by rfl)
    (by rw [←color_shape]; exact todoS)
  have heldV : Held v 35 cursor finish initial.base := held_of_local heldS effV.1 localV
  let base := {v with todo := commitTasks (marker finish cursor rest)}
  obtain ⟨t,exit,values,next,arm,path,liveT,invT,heldT,result,normalTodo⟩ :=
    color_arm_checked a helpers base initial current start finish cursor available 35
      (Split.live_todo liveV _) invV heldV ready.2.2.2.2.2.1
  have armPath : Path a initial start finish v t := by
    have shape : v.todo = .stmt colorArm :: commitTasks (marker finish cursor rest) := todoV
    simpa only [base,Split.restore_todo shape] using path
  obtain ⟨u,tail,done⟩ := finish_route commit invV ready.2.2.1.1 ready.2.2.2.1 armPath liveT invT heldT
    arm (by decide : 5 ≤ 41) result normalTodo
  exact ⟨u,prefixPath.trans (pq.trans (ps.trans (pv.trans tail))),done⟩

#print axioms color_step
end Validator.Showcase.FragmentV1.Lexer.ScanSplit
