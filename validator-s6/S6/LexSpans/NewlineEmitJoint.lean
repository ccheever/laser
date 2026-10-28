import S6.LexSpans.EmitJoint
import S6.LexSpans.ReadEffects
import S6.LexSpans.RootRest
import Validator.Showcase.LexerCore.RootStructural.Newline

/-!
[inferred] The line-ending emit uses the real end/end/column expressions and
Entry.emit_fields at the actual borrowed source State.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired structural newline emission.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def newlineColSource : Surface.Expr := .binary .add (.binary .sub (.var "end") (.field "s" "base")) (.num .size 1)
def newlineInvokeSource : Surface.Stmt := .invoke "emit" (emitArgs (.num .u32 6) (.var "end") (.var "end") newlineColSource)

theorem newline_yes_source_joint (helpers : Joint.HelpersReady)
    (view : RootView a c scope s count) (stack : IndentStack a c a.scratch count paid)
    (endRead : machineRead scope.context scope.loans "end" = .ok (Val.nat .size finish))
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 then 1 else 0)) :
    ∃ t final, Checked lexerS3 a newlineYes c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t ∧
      ScanLine.Prefix fullLayouts fullProgram [newlineInvokeSource] scope .normal final ∧ RootRest scope final := by
  have current := view.ir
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
  have view4 := view.scalar_effect pureImmutable epure kpure
  have borrowedFields := state_emit_borrow view4.fields
  have basePath : ExprPath fullLayouts fullProgram (.field "s" "base") (emitBorrow scope) (Val.nat .size s.base) (emitBorrow scope) :=
    ExprPath.field (state_read (field := "base") borrowedFields (by rfl))
  have endPath : ExprPath fullLayouts fullProgram (.var "end") (emitBorrow scope) (Val.nat .size finish) (emitBorrow scope) :=
    ExprPath.var (emit_borrow_scalar endRead)
  have colPath := size_add (layouts := fullLayouts) (p := fullProgram)
    (size_sub endPath basePath (by change finish ≤ 9007199254740991; omega) ordered)
    (ExprPath.num (k := .size) (n := 1) (by decide)) (by change finish-s.base+1 ≤ 9007199254740991; omega)
  obtain ⟨t,final,h5,e5,finalView,stack5,reads5,sourceCall,other,loans,readonly⟩ := root_emit_joint helpers
    (view4.with_todo (todo := d5.todo)) stack4 6 finish finish (finish-s.base+1) (if s.nref=0 then 1 else 0)
    "$callArgument311" "$callArgument312" "$callArgument313" "$callArgument318" ⟨"lexer.lsr",315,9,[]⟩
    credit (by decide) (Nat.le_refl _) finishBound (by omega) (by omega) (by intro zero; simp only [zero,ite_true]; omega) args
    (ExprPath.num (k := .u32) (n := 6) (by decide)) endPath endPath colPath
  have callChecked : Checked lexerS3 a nlCall d5 .normal [] t := by rw [nlCall_shape]; exact h5
  have all := checked_seq h1 (checked_seq h2 (checked_seq h3 (checked_seq h4 callChecked)))
  have outputBound : s.ntok+(if s.nref = 0 then 1 else 0) ≤ 2*a.n+1 := by have h := credit.1; exact h
  refine ⟨t,final,?_,(epure.weaken (fun _ h => False.elim h)).trans (e5.weaken (fun _ h => token_writes_root outputBound h)),finalView,stack5,?_,sourceCall,?_⟩
  · rw [nl_shape]
    exact all
  · exact kpure.rest.trans (fun n _ ne => reads5 n ne)
  · intro name absent
    exact other name (fun same => absent (by simp [rootWorkingNames,same]))


#print axioms newline_yes_source_joint
end S6.LexSpans
