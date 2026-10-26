import S4Shape.V2.Prep.ScanTemplateCoverage

-- @ref LLP 0002.003#118-s4-the-route — assemble covered string, template and color routes over the original S3 source invariants.
namespace S4Shape.Callee.ScanCoverage.Quoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

theorem template_step (a : EntryInput) (helpers : HelperSummaries a)
    (initial : LexState) (start finish available : Nat)
    (admit : TemplateAdmission accept a initial start finish available)
    (commit : Commit.CommitCovered accept a initial start finish available) :
    RoutingCovered accept a (fun byte => byte = 96) initial start finish available := by
  intro c current cursor rest ready byteEq
  obtain ⟨r,prefixPath,liveR,invR,heldR,todoR⟩ := prefix_route (ordinary := ordinary) a c initial current
    start finish cursor available 96 rest ready (Or.inr (Or.inl rfl)) byteEq
  have byteR : Inputs r [("c@1484",u8 96)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldR ("c@1484",u8 96) (by simp [Held])
  obtain ⟨q,pq,liveQ,invQ,effQ,localQ,agreeQ,todoQ⟩ := enter_test (ordinary := ordinary)
    (conditionCode := testExpr quoteChoice) (flag := false) a r initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveR invR byteR (quote_choice_run (byte := 96)) (by rfl)
    (by rw [←quote_shape]; exact todoR)
  have heldQ : Held q 96 cursor finish initial.base := held_of_local heldR effQ.1 localQ
  have byteQ : Inputs q [("c@1484",u8 96)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldQ ("c@1484",u8 96) (by simp [Held])
  obtain ⟨s,ps,liveS,invS,effS,localS,agreeS,todoS⟩ := enter_test (ordinary := ordinary)
    (conditionCode := testExpr templateChoice) (flag := true) a q initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveQ invQ byteQ (template_choice_run (byte := 96)) (by rfl)
    (by rw [←template_shape]; exact todoQ)
  have heldS : Held s 96 cursor finish initial.base := held_of_local heldQ effS.1 localS
  let base := {s with todo := commitTasks (marker finish cursor rest)}
  obtain ⟨t,exit,values,next,arm,path,liveT,invT,heldT,result,normalTodo⟩ :=
    template_arm_checked (ordinary := ordinary) (admit := admit) a helpers base initial current start finish cursor available 96
      (Split.live_todo liveS _) invS heldS ready.2.2.2.2.2.1
  have armPath : Path accept a initial start finish s t := by
    have shape : s.todo = .stmt templateArm :: commitTasks (marker finish cursor rest) := todoS
    simpa only [base,Split.restore_todo shape] using path
  obtain ⟨u,tail,done⟩ := finish_route (ordinary := ordinary) (commit := commit) invS ready.2.2.1.1 ready.2.2.2.1 armPath liveT invT heldT
    arm (by decide : 4 ≤ 41) result normalTodo
  exact ⟨u,prefixPath.trans (pq.trans (ps.trans tail)),done⟩

 theorem covered (a : EntryInput) (helpers : HelperSummaries a)
    (initial : LexState) (start finish available : Nat)
    (admit : TemplateAdmission accept a initial start finish available)
    (commit : Commit.CommitCovered accept a initial start finish available) :
    RoutingCovered accept a QuotedColor initial start finish available := by
  intro c current cursor rest ready selected
  rcases selected with quote | template | color
  · exact quoted_string_step (ordinary := ordinary) a initial start finish available commit c current cursor rest ready quote
  · exact template_step (ordinary := ordinary) a helpers initial start finish available admit commit c current cursor rest ready template
  · exact color_step (ordinary := ordinary) a helpers initial start finish available commit c current cursor rest ready color

#print axioms covered
end S4Shape.Callee.ScanCoverage.Quoted
