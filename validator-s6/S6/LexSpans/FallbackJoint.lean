import S6.LexSpans.RootRest
import S6.LexSpans.EmitJoint
import S6.LexSpans.ReadEffects
import Validator.Showcase.LexerCore.RootSnapshot.Fallback

/-!
[inferred] The declaration fallback composes the real emit_fields call; all
source arguments are evaluated after the exclusive token reservation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — declaration fallback newline.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic S6.Surface S6.Pilot S6.ScanLine
open RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def fallbackSource : List Surface.Stmt := [.invoke "emit" (emitArgs (.num .u32 6) (.field "s" "base") (.field "s" "base") (.num .size 1))]

theorem fallback_joint (a : EntryInput) (helpers : Joint.HelpersReady)
    (c : Config) (s : LexState) (count paid : Nat)
    (view : RootView a c source s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) :
    ∃ t final, Checked lexerS3 a fallbackNewline c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      ScanLine.Prefix fullLayouts fullProgram fallbackSource source .normal final ∧ RootRest source final := by
  have current := view.ir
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
  have view3 := view.scalar_effect immutable epure kpure
  have basePath : ExprPath fullLayouts fullProgram (.field "s" "base") (emitBorrow source)
      (Val.nat .size s.base) (emitBorrow source) := ExprPath.field
    (state_read (state_emit_borrow view.fields) (by rfl : getField (.record (stateFields s)) "base" = .ok (Val.nat .size s.base)))
  obtain ⟨t,final,h4,e4,view4,stack4,reads4,sourcePath,sourceOther,loans,readonly⟩ :=
    root_emit_joint helpers (view3.with_todo (todo := d4.todo)) sm3
      6 s.base s.base 1 1 "$callArgument162" "$callArgument163" "$callArgument164" "$callArgument165"
      ⟨"lexer.lsr",239,9,[]⟩ credit (by decide) (by omega) current.2.2.2.1.2.2.2.2.1
      (by omega) (by omega) (by intro _; omega) args
      (ExprPath.num (k := .u32) (n := 6) (by decide)) basePath basePath (ExprPath.num (k := .size) (n := 1) (by decide))
  have call : Checked lexerS3 a fbCall d4 .normal [] t := by rw [fb_call_shape]; exact h4
  have outputBound : s.ntok+(if s.nref = 0 then 1 else 0) ≤ 2*a.n+1 := by
    have := credit.1
    have h : (if s.nref = 0 then 1 else 0) ≤ 1 := by split <;> omega
    omega
  refine ⟨t,final,?_,(epure.weaken (fun _ h => False.elim h)).trans
      (e4.weaken (fun _ h => token_writes_root outputBound h)),
    view4,stack4,?_,sourcePath,(fun name absent => sourceOther name (fun h => absent (by simp [rootWorkingNames,h])))⟩
  · rw [fb_shape]
    exact checked_seq h1 (checked_seq h2 (checked_seq h3 call))
  · exact kpure.rest.trans (fun name _ ne => reads4 name ne)


#print axioms fallback_joint
end S6.LexSpans
