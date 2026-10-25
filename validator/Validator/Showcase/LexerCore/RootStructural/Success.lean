import Validator.Showcase.LexerCore.RootStructural.Todo
import Validator.Showcase.LexerCore.RootStructural.Attributes
import Validator.Showcase.LexerCore.RootStructural.Newline

/-! [inferred] Compose the frozen success subtree and the selecting refusal test.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — root structural success is a finite safe source path.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem success_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a success c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t := by
  have cap := stack.2.1
  have start : Inputs c (s.values "s@5117" ++ [("count@5214",u64 count)]) := by
    intro nv hn
    rcases List.mem_append.mp hn with hs | hs
    · exact current.2.2.2.2.1 nv (List.mem_append_left _ hs)
    · have eq := List.mem_singleton.mp hs
      subst nv
      exact current.2.2.2.2.1 _ (by simp)
  let d := {c with todo := .stmt newline :: c.todo}
  obtain ⟨m,ha,ea,ka⟩ := attributes_checked a d s count cap (Split.live_todo current.2.1 _) current.1 start
  have cm : Current a m s count := current_after_attrs current ea ha.immutable ka
  have sm := stack_after_attrs current.1 ea stack
  let next := {m with todo := c.todo}
  have fm : Inputs next [("end@5725",u64 finish)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact (ka "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  obtain ⟨t,hn,en,ct,st,kn⟩ := newline_checked a helpers next s count paid finish (current_todo cm _) sm ordered finishBound fm credit
  refine ⟨t,?_,(ea.weaken (fun _ h => attr_writes_root current.1 h)).trans en,ct,st,ka.rest.trans kn⟩
  rw [success_shape]
  exact checked_seq ha hn

def recoveryEnv : Env := [("refusal@6753",u32 0)]
def recoveryPrepEnv : Env := [("$equalityRight270",u32 0),("$equalityLeft269",u32 0)] ++ recoveryEnv

theorem recovery_prep_exec :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths recoveryEnv testPrep = .ok (recoveryPrepEnv,none) := by
  simp [testPrep,recovery,right,left,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
    Symbolic.exec,Symbolic.eval,Symbolic.read,recoveryEnv,recoveryPrepEnv,keep,u32,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

theorem recovery_prep_test : Symbolic.eval recoveryPrepEnv Symbolic.noLengths test = .ok (.bool false) := by
  simp [test,recovery,right,left,afterSnapshot,lineTail,body,outer,LaserFragment.fn_935,LaserFragment.stmt_935_0,
    Symbolic.eval,Symbolic.read,recoveryEnv,recoveryPrepEnv,u32,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,CoreRules.unsigned_eq,CoreRules.bits_beq,Width.bits,Value.asBool]

theorem recovery_success_checked (a : EntryInput) (helpers : HelperSummaries a)
    (c : Config) (s : LexState) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (refusal : Inputs c [("refusal@6753",u32 0)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t, Checked lexerS3 a recovery c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Current a t (newlined s) count ∧
      IndentStack a t a.scratch count paid ∧ KeepRest c t := by
  let d := {c with todo := .branch test failure success :: c.todo}
  obtain ⟨m,hp,mlive,meffect,agree,mkeep⟩ := pure_checked a testPrep d keep (Split.live_todo current.2.1 _)
    keep_params refusal recovery_prep_exec
  have realTest : evalBool m.frame m.state test = .ok false := by
    unfold evalBool
    rw [Symbolic.eval_sound agree (Symbolic.noLengths_sound _ _) test _ recovery_prep_test]
    rfl
  let next := {m with todo := c.todo}
  have cm : Current a next s count := current_after_attrs current (meffect.weaken (fun _ h => False.elim h)) hp.immutable mkeep
  have sm := stack_after_attrs current.1 (meffect.weaken (fun _ h => False.elim h)) stack
  have fm : Inputs next [("end@5725",u64 finish)] := by
    intro nv hm
    have eq := List.mem_singleton.mp hm
    subst nv
    exact (mkeep "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  obtain ⟨t,hb,beffect,ct,st,k⟩ := success_checked a helpers next s count paid finish (current_todo cm _) sm ordered finishBound fm credit
  refine ⟨t,?_,(meffect.weaken (fun _ h => False.elim h)).trans beffect,ct,st,mkeep.rest.trans k⟩
  rw [recovery_shape]
  exact checked_ite test hp realTest hb

#print axioms recovery_success_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
