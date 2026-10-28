import S6.LexSpans.NewlineEmitJoint

/-!
[inferred] The actual depth test selects a real newline emit or a skipped arm.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired complete structural newline.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def newlineStatementSource : Surface.Stmt := .branch (.binary .eq (.field "s" "depth") (.num .size 0)) [newlineInvokeSource] []

theorem newline_source_joint (helpers : Joint.HelpersReady)
    (view : RootView a c scope s count) (stack : IndentStack a c a.scratch count paid)
    (endRead : machineRead scope.context scope.loans "end" = .ok (Val.nat .size finish))
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t final, Checked lexerS3 a newline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      ScanLine.Prefix fullLayouts fullProgram [newlineStatementSource] scope .normal final ∧ RootRest scope final := by
  have current := view.ir
  have live := current.2.1
  have buffers := current.1
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have depthBound : s.depth < 2^64 := by have := current.2.2.2.1.2.2.1; omega
  have start : Inputs c [("s@5117.depth",u64 s.depth)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d := {c with todo := .branch newlineCond newlineYes .skip :: c.todo}
  obtain ⟨m,hp,mlive,meffect,agree,mkeep⟩ := pure_checked a newlinePrep d keep (Split.live_todo live _)
    keep_params start (nl_prep_exec s.depth)
  have realTest : evalBool m.frame m.state newlineCond = .ok (decide (s.depth = 0)) := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) newlineCond _ (nl_prep_test s.depth depthBound)]
    rfl
  let next := {m with todo := c.todo}
  have cm : Current a next s count := current_after_attrs current (meffect.weaken (fun _ h => False.elim h)) hp.immutable mkeep
  have sm := stack_after_attrs buffers (meffect.weaken (fun _ h => False.elim h)) stack
  have fm : Inputs next [("end@5725",u64 finish)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact (mkeep "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  have viewNext := ((view.with_todo (todo := d.todo)).scalar_ir hp meffect mkeep).with_todo (todo := c.todo)
  have sourceTest : ExprPath fullLayouts fullProgram (.binary .eq (.field "s" "depth") (.num .size 0)) scope (.bool (decide (s.depth=0))) scope := by
    have path := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.field (state_read (field := "depth") view.fields (by rfl))) (ExprPath.num (k := .size) (n := 0) (by decide)) depthBound (by decide)
    have values : (s.depth == 0) = decide (s.depth=0) := by apply Bool.eq_iff_iff.mpr; simp
    simpa only [values] using path
  have branch : ∃ t final, Checked lexerS3 a (if decide (s.depth = 0) then newlineYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ RootView a t final (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest next t ∧
      ScanLine.Prefix fullLayouts fullProgram [newlineStatementSource] scope .normal final ∧ RootRest scope final := by
    by_cases depth : s.depth = 0
    · obtain ⟨t,final,h,e,ct,st,k,sourceCall,roots⟩ := newline_yes_source_joint helpers viewNext sm endRead ordered finishBound fm
        (by simpa only [depth,and_true] using credit)
      refine ⟨t,final,by simpa only [depth,decide_true,↓reduceIte] using h,e,
        by simpa only [newlined,emitted,depth,and_true] using ct,st,k,?_,roots⟩
      exact ScanLine.Prefix.branch (by simpa only [depth,decide_true] using sourceTest) (by simpa only [ite_true,List.append_nil] using sourceCall)
    · refine ⟨next,scope,?_,Split.effect_refl (Split.live_todo mlive _),?_,sm,(Keeps.refl _ _).rest,?_,RootRest.refl⟩
      · simpa [depth] using checked_skip lexerS3 a next
      · simpa only [newlined,depth,and_false,↓reduceIte,Nat.add_zero] using viewNext
      · exact ScanLine.Prefix.branch (by simpa only [depth,decide_false] using sourceTest) ScanLine.Prefix.nil
  obtain ⟨t,final,hb,beffect,ct,st,k,sourcePath,roots⟩ := branch
  refine ⟨t,final,?_,(meffect.weaken (fun _ h => False.elim h)).trans beffect,ct,st,mkeep.rest.trans k,sourcePath,roots⟩
  rw [newline_shape]
  exact checked_ite newlineCond hp realTest hb


#print axioms newline_source_joint
end S6.LexSpans
