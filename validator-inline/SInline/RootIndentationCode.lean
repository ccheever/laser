import SInline.RootSnapshotCode
import SInline.PureRewrite
import S4Shape.V2.RootJoint.TabStage

-- @ref LLP 0002.003#118-s4-the-route — retain root indentation boundaries while selected emit calls are rewritten beneath them.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def indentation : Stmt := RootCode.rewrite Indentation.indentation
def flags : Stmt := RootCode.rewrite Indentation.flags
def scanConditional : Stmt := RootCode.rewrite Indentation.scanConditional
def recovery : Stmt := RootCode.rewrite Stages.recovery
def advance : Stmt := RootCode.rewrite Stages.advance

theorem after_shape : RootSnapshotCode.afterSnapshot = .seq indentation
    (.seq flags (.seq (.seq scanConditional recovery) advance)) := rfl
theorem recovery_tasks (a : EntryInput) : RootCode.stageTasks a (.recovery base) =
    .stmt recovery :: .stmt advance :: RootCode.marker base a.n := rfl

end SInline.RootIndentation
