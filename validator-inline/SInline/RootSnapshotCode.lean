import SInline.RootDeclarationCode
import S4Shape.V2.RootJoint.SnapshotStage

-- @ref LLP 0002.003#118-s4-the-route — retain V2's snapshot boundaries while rewriting its single selected helper call.
namespace SInline.RootSnapshotCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def snapshot : Stmt := RootCode.rewrite SnapshotCopy.snapshot
def afterSnapshot : Stmt := RootCode.rewrite Stages.afterSnapshot

theorem line_tail_shape : RootCode.lineTail = .seq snapshot afterSnapshot := rfl
theorem front_shape : left snapshot = .seq
    (.seq SnapshotCopy.indentAssign (.seq RootDeclaration.declaration SnapshotCopy.countInit)) SnapshotCopy.savedScalars := rfl
theorem right_unchanged : right snapshot = right SnapshotCopy.snapshot := rfl
theorem after_tasks (a : EntryInput) : RootCode.stageTasks a (.afterSnapshot base) =
    .stmt afterSnapshot :: RootCode.marker base a.n := rfl

end SInline.RootSnapshotCode
