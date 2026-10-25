import Validator.Showcase.LexerCore.RootSnapshot.Scalar
import Validator.Showcase.LexerCore.RootSnapshot.CopyChecks

/-! [observed] Scalar snapshot setup from the frozen root body.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scalar saved count/depth and copy cursor initialization.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def saveKeep : List Name := stateKeep++["indent@6095"]

def setupEnv (count depth indent : Nat) : Env :=
  [("count@5214",u64 count),("s@5117.depth",u64 depth),("$initializer112",u64 indent)]
def setup1 (count depth indent : Nat) : Env := ("indent@6095",u64 indent)::setupEnv count depth indent
def setup2 (count depth : Nat) : Env := [("$initializer166",u64 count),("count@5214",u64 count),("s@5117.depth",u64 depth)]
def setup3 (count depth : Nat) : Env :=
  [("saved_depth@6599",u64 depth),("$initializer167",u64 depth),("saved_count@6571",u64 count)]++setup2 count depth

theorem indent_exec (count depth indent : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals stateKeep noLengths (setupEnv count depth indent) indentAssign =
      .ok (setup1 count depth indent,none) := by
  change Symbolic.exec _ _ _ _ (.assign "indent@6095" (.local "$initializer112")) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,setupEnv,setup1,stateKeep,LexState.names,
    LaserFragment.fn_935,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

theorem count_init_exec (count depth : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals saveKeep noLengths
      [("count@5214",u64 count),("s@5117.depth",u64 depth)] countInit = .ok (setup2 count depth,none) := by
  change Symbolic.exec _ _ _ _ (.assign "$initializer166" (.local "count@5214")) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,setup2,saveKeep,stateKeep,LexState.names,
    LaserFragment.fn_935,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

theorem saved_scalars_exec (count depth : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals saveKeep noLengths (setup2 count depth) savedScalars =
      .ok (setup3 count depth,none) := by
  change Symbolic.exec _ _ _ _ (.seq (.assign "saved_count@6571" (.local "$initializer166"))
    (.seq (.assign "$initializer167" (.local "s@5117.depth")) (.assign "saved_depth@6599" (.local "$initializer167")))) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,setup2,setup3,saveKeep,stateKeep,LexState.names,
    LaserFragment.fn_935,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

def rangeEnv (count : Nat) : Env := [("count@5214",u64 count)]
def rangeAfter (count : Nat) : Env :=
  [("j@6629",u64 0),("$rangeEnd169",u64 count),("$rangeStart168",u64 0)]++rangeEnv count

theorem copy_setup_exec (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep noLengths (rangeEnv count) copySetup = .ok (rangeAfter count,none) := by
  change Symbolic.exec _ _ _ _ (.seq (.assign "$rangeStart168" (.lit (u64 0)))
    (.seq (.assign "$rangeEnd169" (.local "count@5214")) (.assign "j@6629" (.local "$rangeStart168")))) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,rangeEnv,rangeAfter,keep,
    LaserFragment.fn_935,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

theorem cursor_setup_exec (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep noLengths (rangeAfter count) cursorSetup =
      .ok (("$rangeCursor170",u64 0)::rangeAfter count,none) := by
  change Symbolic.exec _ _ _ _ (.assign "$rangeCursor170" (.local "$rangeStart168")) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,rangeEnv,rangeAfter,keep,
    LaserFragment.fn_935,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

def refusalKeep : List Name := keep.filter (· != "refusal@6753")
theorem refusal_exec :
    Symbolic.exec LaserFragment.fn_935.locals refusalKeep noLengths [] refusalSetup =
      .ok ([("refusal@6753",u32 0),("$initializer179",u32 0)],none) := by
  change Symbolic.exec _ _ _ _ (.seq (.assign "$initializer179" (.lit (u32 0)))
    (.assign "refusal@6753" (.local "$initializer179"))) = _
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,refusalKeep,keep,
    LaserFragment.fn_935,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
