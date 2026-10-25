import Validator.Showcase.LexerCore.RootStructural.AttributeChecks
import Validator.Showcase.LexerCore.RootStructural.NewlineCode
import Validator.Showcase.LexerCore.RootStructural.TokenPreservation

/-! [inferred] Budgeted structural newline, including suppression after refusals.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked helper composition with explicit one-slot credit.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config}

def KeepRest (c t : Config) : Prop := ∀ name ∈ keep, name ≠ "s@5117.ntok" →
  t.frame.read t.state name = c.frame.read c.state name

theorem Keeps.rest (h : Keeps keep c t) : KeepRest c t := fun n hn _ => h n hn
theorem KeepRest.trans (h : KeepRest c t) (k : KeepRest t u) : KeepRest c u :=
  fun n hn ne => (k n hn ne).trans (h n hn ne)

theorem symbolic_inputs (agree : Symbolic.Agrees c.frame c.state env)
    (self : ∀ nv ∈ xs, Symbolic.read env nv.1 = .ok nv.2) : Inputs c xs :=
  fun nv hn => agree nv.1 nv.2 (self nv hn)

def emitted (s : LexState) : LexState := {s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}
def newlined (s : LexState) : LexState := {s with ntok := s.ntok+(if s.nref = 0 ∧ s.depth = 0 then 1 else 0)}

theorem current_after_emit (current : Current a c s count)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)))
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (afterInputs : Inputs t ((emitted s).values "s@5117"))
    (afterPrefix : TokenPrefix a t (emitted s).ntok)
    (reads : ∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) :
    Current a t (emitted s) count := by
  rcases current with ⟨buffers,live,callers,bounded,inputs,tokPrefix,refPrefix⟩
  refine ⟨root_buffers_after buffers effect.1 effect.2.2.2.2.2.1 immutable,
    Split.live_after live effect,effect.2.1.trans callers,⟨afterPrefix.1,bounded.2⟩,?_,afterPrefix,
    refusalPrefix_after_token buffers effect afterPrefix.1 refPrefix⟩
  apply afterInputs.join
  intro nv hn
  simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
  rcases hn with rfl | rfl | rfl
  all_goals
    rw [reads _ (by simp)]
    exact inputs _ (by simp)

theorem newline_yes_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a newlineYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t := by
  have live := current.2.1
  have buffers := current.1
  have hn : a.n ≤ 16777214 := buffers.1.1.1
  have start : Inputs c (nlEnv0 s.base finish) := by
    intro nv hm
    simp only [nlEnv0,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact finishRead _ (by simp)
    · exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d1 := {c with todo := .stmt (right newlineYes) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a nlArgs d1 keep (Split.live_todo live _) keep_params start (nl_args_exec s.base finish)
  have i1 := symbolic_inputs a1 (xs := nlEnv1 s.base finish) (by simp [nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt (right (right newlineYes)) :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2⟩ := pure_checked a nlSub d2 keep (Split.live_todo l1 _) keep_params i1 (nl_sub_exec s.base finish ordered (by omega))
  have i2 := symbolic_inputs a2 (xs := nlEnv2 s.base finish) (by simp [nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  let d3 := {m2 with todo := .stmt (right (right (right newlineYes))) :: c.todo}
  obtain ⟨m3,h3,l3,e3,a3,k3⟩ := pure_checked a nlGuard d3 keep (Split.live_todo l2 _) keep_params i2 (nl_guard_exec s.base finish (by omega))
  have i3 := symbolic_inputs a3 (xs := nlEnv2 s.base finish) (by simp [nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  let d4 := {m3 with todo := .stmt nlCall :: c.todo}
  obtain ⟨m4,h4,l4,e4,a4,k4⟩ := pure_checked a nlCol d4 keep (Split.live_todo l3 _) keep_params i3 (nl_col_exec s.base finish)
  have args := symbolic_inputs a4 (xs := [("$callArgument311",u32 6),("$callArgument312",u64 finish),
    ("$callArgument313",u64 finish),("$callArgument318",u64 (finish-s.base+1))])
    (by simp [nlEnv4,nlEnv2,nlEnv1,nlEnv0,Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m4 (fun _ => False) := e1.trans (e2.trans (e3.trans e4))
  have kpure : Keeps keep c m4 := k1.trans (k2.trans (k3.trans k4))
  have pureImmutable := immutable_trans h1.immutable (immutable_trans h2.immutable (immutable_trans h3.immutable h4.immutable))
  have cm4 : Current a m4 s count := current_after_attrs current (epure.weaken (fun _ h => False.elim h)) pureImmutable kpure
  have stack4 := stack_after_attrs buffers (epure.weaken (fun _ h => False.elim h)) stack
  let d5 := {m4 with todo := c.todo}
  obtain ⟨t,h5,e5,s5,p5,credit5,reads5⟩ := root_emit_checked a helpers d5 s "$callArgument311" "$callArgument312" "$callArgument313" "$callArgument318"
    ⟨"lexer.lsr",315,9,[]⟩ 6 finish finish (finish-s.base+1) (if s.nref = 0 then 1 else 0)
    (Split.live_todo l4 _) cm4.2.2.2.2.1.append.1 args (root_tokens cm4.1) cm4.2.2.2.1 cm4.2.2.2.2.2.1 credit
    (by decide) (by omega) finishBound (by omega) (by omega) (by intro zero; simp [zero])
  have after : Current a t (emitted s) count := current_after_emit cm4 e5 h5.immutable s5 p5 reads5
  have stack5 := stack_after_token cm4.1 e5 p5.1 stack4
  have callChecked : Checked lexerS3 a nlCall d5 .normal [] t := by rw [nlCall_shape]; exact h5
  have all := checked_seq h1 (checked_seq h2 (checked_seq h3 (checked_seq h4 callChecked)))
  have outputBound : s.ntok+(if s.nref = 0 then 1 else 0) ≤ 2*a.n+1 := by have := credit5.1; omega
  refine ⟨t,?_,(epure.weaken (fun _ h => False.elim h)).trans (e5.weaken (fun _ h => token_writes_root outputBound h)),after,stack5,?_⟩
  · rw [nl_shape]
    exact all
  · exact kpure.rest.trans (fun n _ ne => reads5 n ne)

theorem newline_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a newline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t := by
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
  have branch : ∃ t, Checked lexerS3 a (if decide (s.depth = 0) then newlineYes else .skip) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest next t := by
    by_cases depth : s.depth = 0
    · obtain ⟨t,h,e,ct,st,k⟩ := newline_yes_checked a helpers next s count paid finish cm sm ordered finishBound fm
        (by simpa only [depth,and_true] using credit)
      exact ⟨t,by simpa only [depth,decide_true,↓reduceIte] using h,e,
        by simpa only [newlined,emitted,depth,and_true] using ct,st,k⟩
    · refine ⟨next,?_,Split.effect_refl (Split.live_todo mlive _),?_,sm,(Keeps.refl _ _).rest⟩
      · simpa [depth] using checked_skip lexerS3 a next
      · simpa only [newlined,depth,and_false,↓reduceIte,Nat.add_zero] using cm
  obtain ⟨t,hb,beffect,ct,st,k⟩ := branch
  refine ⟨t,?_,(meffect.weaken (fun _ h => False.elim h)).trans beffect,ct,st,mkeep.rest.trans k⟩
  rw [newline_shape]
  exact checked_ite newlineCond hp realTest hb

#print axioms newline_checked
#print axioms newline_yes_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
