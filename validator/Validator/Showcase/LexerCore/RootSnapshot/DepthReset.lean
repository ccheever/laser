import Validator.Showcase.LexerCore.RootSnapshot.NewlineSyntax
import Validator.Showcase.LexerCore.RootSnapshot.Scalar

/-! [inferred] Declaration reset writes the actual state slot and retains memory resources.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reset only after a checked declaration test.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def depthKeep : List Name := keep.filter (· != "s@5117.depth")
def zeroDepth (s : LexState) : LexState := {s with depth := 0}
def depthEnv (a : EntryInput) (s : LexState) (count : Nat) : Env :=
  ("$assignmentRhs124",u64 0)::(s.values "s@5117"++[("count@5214",u64 count),
    ("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)])

theorem depth_setup_exec : Symbolic.exec LaserFragment.fn_935.locals keep noLengths [] depthSetup =
    .ok ([("$assignmentRhs124",u64 0)],none) := by
  change Symbolic.exec _ _ _ _ (.assign "$assignmentRhs124" (.lit (u64 0))) = _
  simp [Symbolic.exec,Symbolic.eval,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,keep,LaserFragment.fn_935,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,Width.bits]

theorem depth_assign_exec (a : EntryInput) (s : LexState) (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals depthKeep noLengths (depthEnv a s count) depthAssign =
      .ok (("s@5117.depth",u64 0)::depthEnv a s count,none) := by
  change Symbolic.exec _ _ _ _ (.assign "s@5117.depth" (.local "$assignmentRhs124")) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,depthEnv,depthKeep,keep,LaserFragment.fn_935,
    u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

theorem depth_assign_checked (a : EntryInput) (c : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (rhs : Inputs c [("$assignmentRhs124",u64 0)]) :
    ∃ t, Checked lexerS3 a depthAssign c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Current a t (zeroDepth s) count ∧
      IndentStack a t a.scratch count paid ∧ Keeps depthKeep c t := by
  have inputs : Inputs c (depthEnv a s count) := by
    apply rhs.join current.2.2.2.2.1
  have subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ depthKeep := by
    simp [LaserFragment.fn_935,paramNames,depthKeep,keep]
  obtain ⟨t,h,live,effect,agree,keeps⟩ := pure_checked a depthAssign c depthKeep current.2.1 subset inputs
    (depth_assign_exec a s count)
  have reads : Inputs t ((zeroDepth s).values "s@5117"++[("count@5214",u64 count),
      ("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) := by
    apply snapshot_inputs agree
    simp [depthEnv,zeroDepth,LexState.values,Symbolic.read,Option.toExcept]
  have mem : t.state.mem = c.state.mem := funext fun x => (effect.2.2.2.2.1 x (by simp)).1
  have init : t.state.initialized = c.state.initialized := funext fun x => (effect.2.2.2.2.1 x (by simp)).2
  have bounded : (zeroDepth s).Bounded a := by
    rcases current.2.2.2.1 with ⟨tok,refs,depth,line,base,seen,first,second⟩
    exact ⟨tok,refs,by change 0 ≤ a.n; omega,line,base,seen,first,second⟩
  refine ⟨t,h,effect,?_,stack_after_attrs current.1 (effect.weaken (fun _ h => False.elim h)) stack,keeps⟩
  refine ⟨root_buffers_after current.1 effect.1 effect.2.2.2.2.2.1 h.immutable,live,
    effect.2.1.trans current.2.2.1,bounded,reads,?_,?_⟩
  · simpa only [TokenPrefix,Initialized,mem,init,zeroDepth] using current.2.2.2.2.2.1
  · simpa only [RefusalPrefix,Initialized,mem,init,zeroDepth] using current.2.2.2.2.2.2

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
