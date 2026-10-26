import S4Shape.V2.ScanJoint.StringLoopCode

-- @ref LLP 0002.003#118-s4-the-route — retain the string closed flag at real loop checkpoints inside the joint replay.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Facts (o : ScanProgress.Origin) (f v : Config) (pos : Nat) : Prop where
  color : Color.Facts o f v pos o.finish
  closedF : f.frame.read f.state "closed@2835" = .ok (.bool false)
  closedV : v.frame.read v.state "closed@2835" = .ok (.bool false)

theorem Facts.with_todo (h : Facts o f v pos) (todoF todoV : List Task) :
    Facts o {f with todo := todoF} {v with todo := todoV} pos :=
  ⟨h.color.with_todo _ _,h.closedF,h.closedV⟩

theorem Facts.frozenInputs (h : Facts o f v pos) : Inputs f (ScanSplit.Quoted.quoteEnv pos o.finish) := by
  intro nv member
  simp only [ScanSplit.Quoted.quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact h.color.frozen.inputs _ (by simp [ScanSplit.Quoted.colorEnv])
  · exact h.color.frozen.inputs _ (by simp [ScanSplit.Quoted.colorEnv])
  · exact h.closedF

theorem Facts.variantInputs (h : Facts o f v pos) : Inputs v (ScanSplit.Quoted.quoteEnv pos o.finish) := by
  intro nv member
  simp only [ScanSplit.Quoted.quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact h.color.variant.inputs _ (by simp [ScanProgress.Decimal.env])
  · exact h.color.variant.inputs _ (by simp [ScanProgress.Decimal.env])
  · exact h.closedV

theorem Facts.quoteFrame (h : Facts o f v pos) : ScanSplit.Quoted.QuoteFrame o.af o.finish f pos :=
  ⟨h.color.frozen.source,h.color.frozen.live,h.frozenInputs⟩

theorem prepare_pair (h : Facts o f v pos) (ordered : pos ≤ o.finish) (bound : o.finish ≤ o.af.n)
    (todoF : f.todo = .stmt ScanSplit.Quoted.quotePrep :: restF)
    (todoV : v.todo = .stmt prep :: restV) :
    ∃ t u, PairedPath o f v t u ∧ Facts o t u pos ∧
      ReadEffect Color.keep f.frame f.state t.state ∧ ReadEffect Color.keep v.frame v.state u.state ∧
      t.todo = restF ∧ u.todo = restV ∧
      evalBool t.frame t.state ScanSplit.Quoted.quoteCondition = .ok (decide (pos < o.finish)) ∧
      evalBool u.frame u.state condition = .ok (decide (pos < o.finish)) := by
  have hn : o.af.n ≤ 16777214 := h.color.frozen.source.1.1.1
  have hnV : o.av.n ≤ 16777214 := by simpa only [o.same.2.2.2.2.1] using hn
  have boundV : o.finish ≤ o.av.n := by simpa only [o.same.2.2.2.2.1] using bound
  obtain ⟨outF,runF,testF,cursorF,closedF⟩ := frozen_prep_certificate o.af f.state.mem pos o.finish hn ordered bound
  obtain ⟨outV,runV,testV,cursorV,closedV⟩ := prep_certificate o.av v.state.mem pos o.finish hnV ordered boundV
  obtain ⟨t,u,path,facts,frameF,frameV,readF,readV,agreeF,agreeV,todoT,todoU⟩ :=
    Color.read_exec_pair_env h.color h.frozenInputs h.variantInputs todoF todoV runF runV cursorF cursorV
  refine ⟨t,u,path,⟨facts,agreeF _ _ closedF,agreeV _ _ closedV⟩,readF,readV,todoT,todoU,?_,?_⟩
  · unfold evalBool
    rw [Symbolic.eval_sound agreeF (Symbolic.noLengths_sound _ _) _ _ testF]
    rfl
  · unfold evalBool
    rw [Hoare.Symbolic.eval_sound agreeV (Hoare.Symbolic.noLengths_sound _ _) _ _ testV]
    rfl

#print axioms prepare_pair
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
