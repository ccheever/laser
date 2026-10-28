import SInline.RootDeclarationBranch
import SInline.RootStageBlocksAgree
import S4Shape.V2.RootJoint.ScalarBlocks

-- @ref LLP 0002.003#118-s4-the-route — pair the declaration short-circuit preparation and its skipped helper branch.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem prep_pair (calls : Calls) (a : EntryInput) (c d : Config) (s : LexState) (count indent begin finish : Nat)
    (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (indentBound : indent ≤ a.n) (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (indentRead : Inputs c [("indent@6095",u64 indent)]) (indentReadV : Inputs d [("indent@6095",u64 indent)]) (coords : Inputs c (declArgsEnv begin finish)) :
    ∃ t u b, Checked lexerS3 a declPrep c .normal [] t ∧ Checked inlineProgram a S4Shape.V2.RootJoint.SnapshotCopy.Declaration.prep d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect inlineRoot d u (fun _ => False) ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ Inputs u [("$shortCircuitResult120",.bool b)] ∧
      (b = true → 0 < s.depth) := by
  have hn : a.n ≤ 16777214 := current.1.1.1.1
  have db : s.depth < 2^64 := by have := current.2.2.2.1.2.2.1; omega
  have ib : indent < 2^64 := by omega
  have startF : Inputs c (declEnv0 s.depth indent) := by
    intro nv member
    simp only [declEnv0,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact current.2.2.2.2.1 ("s@5117.depth",u64 s.depth) (by simp [LexState.values])
    · exact indentRead _ (by simp)
  have startV : Inputs d (declEnv0 s.depth indent) := by
    intro nv member
    simp only [declEnv0,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape "s@5117.depth" (by decide +kernel)).symm.trans
        ((pair.reads "s@5117.depth" (by simp [Stages.readNames,Stages.coreNames])).symm.trans
          (current.2.2.2.2.1 ("s@5117.depth",u64 s.depth) (by simp [LexState.values])))
    · exact indentReadV _ (by simp)
  have cert1 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep CoreRules.Symbolic.noLengths (declEnv0 s.depth indent) declA = .ok (declEnvA s.depth indent,none) := by exact decl_a_exec s.depth indent db
  obtain ⟨p1,q1,h1,g1,e1,f1,pair1,k1,l1,a1,b1⟩ := RootStageBlocks.pure_agrees a
    {c with todo := .stmt (.seq declB (.seq declC declD)) :: c.todo} {d with todo := .stmt (.seq Scalar.partB (.seq Scalar.partC Scalar.partD)) :: d.todo}
    declA Scalar.partA _ _ _ _ (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    (agrees_of_inputs startF) (agrees_of_inputs startV) cert1 (Scalar.execA s.depth indent db)
  have q1Live := Split.live_after (Split.live_todo liveV _) f1
  have cm1 := current_after_scalar current e1 h1.immutable (Keeps.state k1)
  have cert2 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep CoreRules.Symbolic.noLengths (declEnvA s.depth indent) declB = .ok (declEnvB s.depth indent,none) := by exact decl_b_exec s.depth indent ib
  obtain ⟨p2,q2,h2,g2,e2,f2,pair2,k2,l2,a2,b2⟩ := RootStageBlocks.pure_agrees a
    {p1 with todo := .stmt (.seq declC declD) :: c.todo} {q1 with todo := .stmt (.seq Scalar.partC Scalar.partD) :: d.todo}
    declB Scalar.partB _ _ _ _ (Split.live_todo cm1.2.1 _) (AttributeStep.pair_todo pair1 _ _) (Split.live_todo q1Live _)
    (a1) (b1) cert2 (Scalar.execB s.depth indent db ib)
  have q2Live := Split.live_after (Split.live_todo q1Live _) f2
  have cm2 := current_after_scalar cm1 e2 h2.immutable (Keeps.state k2)
  have cert3 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep CoreRules.Symbolic.noLengths (declEnvB s.depth indent) declC = .ok (declEnvC s.depth indent,none) := by exact decl_c_exec s.depth indent
  obtain ⟨p3,q3,h3,g3,e3,f3,pair3,k3,l3,a3,b3⟩ := RootStageBlocks.pure_agrees a
    {p2 with todo := .stmt (declD) :: c.todo} {q2 with todo := .stmt (Scalar.partD) :: d.todo}
    declC Scalar.partC _ _ _ _ (Split.live_todo cm2.2.1 _) (AttributeStep.pair_todo pair2 _ _) (Split.live_todo q2Live _)
    (a2) (b2) cert3 (Scalar.execC s.depth indent)
  have q3Live := Split.live_after (Split.live_todo q2Live _) f3
  have cm3 := current_after_scalar cm2 e3 h3.immutable (Keeps.state k3)
  have epure := e1.trans (e2.trans e3)
  have fpure := f1.trans (f2.trans f3)
  have kpure := k1.trans (k2.trans k3)
  have lpure := l1.trans (l2.trans l3)
  have coords3 : Inputs p3 (declArgsEnv begin finish) := by
    intro nv member
    rw [kpure nv.1 (by simp only [declArgsEnv,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl | rfl <;> simp [keep])]
    exact coords nv member
  let flag := declFlag s.depth indent
  have testF : evalBool p3.frame p3.state (.local "$shortCircuitLeft119") = .ok flag := by
    have read := a3 _ _ (by exact (decl_c_reads s.depth indent).1)
    change (p3.frame.read p3.state "$shortCircuitLeft119" >>= Value.asBool) = .ok flag
    rw [read]; rfl
  have testV : evalBool q3.frame q3.state (.local "$shortCircuitResult116") = .ok flag := by
    have read := b3 _ _ (Scalar.readC s.depth indent).1
    change (q3.frame.read q3.state "$shortCircuitResult116" >>= Value.asBool) = .ok flag
    rw [read]; rfl
  have branch : ∃ t u b,
      Checked lexerS3 a (if flag then declarationCallBranch else .skip) {p3 with todo := c.todo} .normal [] t ∧
      Checked inlineProgram a (if flag then callBranchV else .skip) {q3 with todo := d.todo} .normal [] u ∧
      Effect LaserFragment.fn_935 p3 t (fun _ => False) ∧ Effect inlineRoot q3 u (fun _ => False) ∧
      Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep p3 t ∧ Keeps keep q3 u ∧
      Inputs t [("$shortCircuitResult120",.bool b)] ∧ Inputs u [("$shortCircuitResult120",.bool b)] ∧
      (b = true → 0 < s.depth) := by
    cases selected : flag
    · refine ⟨{p3 with todo := c.todo},{q3 with todo := d.todo},false,?_,?_,Split.effect_refl (Split.live_todo cm3.2.1 _),Split.effect_refl (Split.live_todo q3Live _),
        AttributeStep.pair_todo pair3 _ _,Keeps.refl _ _,Keeps.refl _ _,?_,?_,by intro h; contradiction⟩
      · simpa [selected] using checked_skip lexerS3 a {p3 with todo := c.todo}
      · simpa [selected] using checked_skip inlineProgram a {q3 with todo := d.todo}
      · intro nv member; have eq := List.mem_singleton.mp member; subst nv
        simpa only [←selected] using a3 _ _ (by exact (decl_c_reads s.depth indent).2)
      · intro nv member; have eq := List.mem_singleton.mp member; subst nv
        simpa only [←selected] using b3 _ _ (Scalar.readC s.depth indent).2
    · obtain ⟨t,u,b,h,g,post,outF,outV⟩ := call_branch_pair calls a
        {p3 with todo := c.todo} {q3 with todo := d.todo} s count begin finish
        (current_todo cm3 _) (AttributeStep.pair_todo pair3 _ _) (Split.live_todo q3Live _) ordered bound coords3
      obtain ⟨_,e,f,ct,paired,k,l,_,_⟩ := post
      exact ⟨t,u,b,by simpa [selected] using h,by simpa [selected] using g,e,f,paired,k,l,outF,outV,
        fun _ => (of_decide_eq_true selected : 0 < s.depth ∧ indent=0).1⟩
  obtain ⟨t,u,b,hb,gb,eb,fb,after,kb,lb,rb,sb,positive⟩ := branch
  have hd : Checked lexerS3 a declD {p3 with todo := c.todo} .normal [] t := by
    rw [declD_shape]
    exact checked_ite (.local "$shortCircuitLeft119") (checked_skip _ _ _) testF hb
  have gd : Checked inlineProgram a Scalar.partD {q3 with todo := d.todo} .normal [] u := by
    rw [partD_shape]
    exact checked_ite (.local "$shortCircuitResult116") (checked_skip _ _ _) testV gb
  refine ⟨t,u,b,?_,?_,epure.trans eb,fpure.trans fb,after,kpure.trans kb,lpure.trans lb,rb,sb,positive⟩
  · rw [decl_prep_shape]; exact checked_seq h1 (checked_seq h2 (checked_seq h3 hd))
  · have code : S4Shape.V2.RootJoint.SnapshotCopy.Declaration.prep = .seq Scalar.partA (.seq Scalar.partB (.seq Scalar.partC Scalar.partD)) := rfl
    rw [code]; exact checked_seq g1 (checked_seq g2 (checked_seq g3 gd))

#print axioms prep_pair
end SInline.RootDeclaration
