import S4Shape.V2.RootJoint.StageBlocks
import Validator.Showcase.LexerCore.RootSnapshot.Assembly

-- @ref LLP 0002.003#118-s4-the-route — exact literal snapshot stage and live-to-saved loop projections.
namespace S4Shape.V2.RootJoint.SnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def snapshot : Stmt := left Stages.lineTail
def declaration : Stmt := left (right (left (left snapshot)))
def indentAssign : Stmt := left (left (left snapshot))
def countInit : Stmt := right (right (left (left snapshot)))
def savedScalars : Stmt := right (left snapshot)
def copySetup : Stmt := left (right snapshot)
def cursorSetup : Stmt := left (left (right (right snapshot)))
def loop : Stmt := right (left (right (right snapshot)))
def refusalSetup : Stmt := right (right (right snapshot))
def prep : Stmt := match loop with | .while p _ _ _ => p | _ => .skip
def test : Expr := match loop with | .while _ e _ _ => e | _ => .lit (.bool false)
def ann : LoopAnn := match loop with | .while _ _ ann _ => ann | _ => Stages.annotation
def body : Stmt := match loop with | .while _ _ _ b => b | _ => .skip

theorem line_tail_shape : Stages.lineTail = .seq snapshot Stages.afterSnapshot := rfl
theorem snapshot_shape : snapshot = .seq (.seq (.seq indentAssign (.seq declaration countInit)) savedScalars)
    (.seq copySetup (.seq (.seq cursorSetup loop) refusalSetup)) := rfl
theorem loop_shape : loop = .while prep test ann body := rfl
theorem prep_shape : prep = .assign "j@6629" (.local "$rangeCursor170") := rfl
theorem test_shape : test = .binary .lt .unsigned (.local "$rangeCursor170") (.local "$rangeEnd169") := rfl
theorem invariants_shape : ann.invariants =
  [⟨.binary .ge .unsigned (.local "$rangeCursor170") (.lit (.bits .w64 0)),⟨"lexer.lsr",244,5,[]⟩⟩] := rfl
theorem rank_shape : ann.rank = .binary .sub .unsigned (.lit (.bits .w64 9007199254740991)) (.local "$rangeCursor170") := rfl

def headerV (i count : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("$rangeCursor170",u64 i),("$rangeEnd169",u64 count)]

end S4Shape.V2.RootJoint.SnapshotCopy
