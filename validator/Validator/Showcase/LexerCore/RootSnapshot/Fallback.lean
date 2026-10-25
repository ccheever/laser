import Validator.Showcase.LexerCore.RootSnapshot.FallbackCode
import Validator.Showcase.LexerCore.RootStructural.Newline

/-! [inferred] The real fallback call consumes at most the deferred newline credit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — composition through the proved emit summary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem fallback_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) :
    ∃ t, Checked lexerS3 a fallbackNewline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t := by
  have start : Inputs c (fb0 s.base) := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d1 := {c with todo := .stmt (right fallbackNewline) :: c.todo}
  obtain ⟨m1,h1,l1,e1,a1,k1⟩ := pure_checked a fbA d1 keep (Split.live_todo current.2.1 _)
    keep_params start (fb_a_exec s.base)
  have i1 := snapshot_inputs a1 (xs := fb1 s.base) (by simp [fb1,fb0,Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt (right (right fallbackNewline)) :: c.todo}
  obtain ⟨m2,h2,l2,e2,a2,k2⟩ := pure_checked a fbB d2 keep (Split.live_todo l1 _)
    keep_params i1 (fb_b_exec s.base)
  have i2 := snapshot_inputs a2 (xs := fb2 s.base) (by simp [fb2,fb1,fb0,Symbolic.read,Option.toExcept])
  let d3 := {m2 with todo := .stmt fbCall :: c.todo}
  obtain ⟨m3,h3,l3,e3,a3,k3⟩ := pure_checked a fbC d3 keep (Split.live_todo l2 _)
    keep_params i2 (fb_c_exec s.base)
  have args := snapshot_inputs a3 (xs := [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
    ("$callArgument164",u64 s.base),("$callArgument165",u64 1)])
    (by simp [fb3,fb2,fb1,fb0,Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m3 (fun _ => False) := e1.trans (e2.trans e3)
  have kpure : Keeps keep c m3 := k1.trans (k2.trans k3)
  have immutable := immutable_trans h1.immutable (immutable_trans h2.immutable h3.immutable)
  have cm3 := current_after_scalar current epure immutable (Keeps.state kpure)
  have sm3 := stack_after_attrs current.1 (epure.weaken (fun _ h => False.elim h)) stack
  let d4 := {m3 with todo := c.todo}
  obtain ⟨t,h4,e4,s4,p4,credit4,reads4⟩ := root_emit_checked a helpers d4 s
    "$callArgument162" "$callArgument163" "$callArgument164" "$callArgument165"
    ⟨"lexer.lsr",239,9,[]⟩ 6 s.base s.base 1 1 (Split.live_todo l3 _)
    cm3.2.2.2.2.1.append.1 args (root_tokens cm3.1) cm3.2.2.2.1 cm3.2.2.2.2.2.1 credit
    (by decide) (by omega) current.2.2.2.1.2.2.2.2.1 (by omega) (by omega) (by intro _; omega)
  have call : Checked lexerS3 a fbCall d4 .normal [] t := by rw [fb_call_shape]; exact h4
  have outputBound : s.ntok+(if s.nref = 0 then 1 else 0) ≤ 2*a.n+1 := by have := credit4.1; omega
  refine ⟨t,?_,(epure.weaken (fun _ h => False.elim h)).trans
      (e4.weaken (fun _ h => token_writes_root outputBound h)),
    current_after_emit cm3 e4 h4.immutable s4 p4 reads4,
    stack_after_token cm3.1 e4 p4.1 sm3,?_⟩
  · rw [fb_shape]
    exact checked_seq h1 (checked_seq h2 (checked_seq h3 call))
  · exact kpure.rest.trans (fun name _ ne => reads4 name ne)

#print axioms fallback_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
