import SInline.RootCode
import SInline.EmitArguments
import S4Shape.V2.RootJoint.FallbackScalar

-- @ref LLP 0002.003#118-s4-the-route — identify the actual rewritten declaration subtree and its cloned fallback emit without changing the frozen or V2 bodies.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def declaration : Stmt := RootCode.rewrite SnapshotCopy.declaration
def yes : Stmt := RootCode.rewrite SnapshotCopy.Declaration.yes
def depthSetup : Stmt := SnapshotCopy.Declaration.depthSetup
def depthAssign : Stmt := SnapshotCopy.Declaration.depthAssign
def newlineChoice : Stmt := RootCode.rewrite SnapshotCopy.Declaration.newlineChoice
def choicePrep : Stmt := SnapshotCopy.Declaration.choicePrep
def choiceCond : Expr := SnapshotCopy.Declaration.choiceCond
def manual : Stmt := SnapshotCopy.Declaration.manual
def fallback : Stmt := RootCode.rewrite SnapshotCopy.Declaration.fallback
def fallbackCall : Stmt := Sites.emit01.expanded

theorem declaration_shape : declaration = .ite SnapshotCopy.Declaration.prep SnapshotCopy.Declaration.cond yes .skip := rfl
theorem yes_shape : yes = .seq depthSetup (.seq depthAssign newlineChoice) := rfl
theorem choice_shape : newlineChoice = .ite choicePrep choiceCond manual fallback := rfl
theorem fallback_shape : fallback = .seq SnapshotCopy.Declaration.FallbackScalar.aV
    (.seq SnapshotCopy.Declaration.FallbackScalar.bV (.seq SnapshotCopy.Declaration.FallbackScalar.cV fallbackCall)) := rfl
theorem fallback_call_shape : RootCode.rewrite SnapshotCopy.Declaration.fallbackCall = fallbackCall := rfl

end SInline.RootDeclaration
