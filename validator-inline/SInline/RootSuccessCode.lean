import SInline.RootNewlineCode

-- @ref LLP 0002.003#118-s4-the-route — retain the root success and recovery boundaries with their actual cloned structural-newline body.
namespace SInline.RootSuccessCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.RootMemory
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def success : Stmt := RootCode.rewrite AttributeCode.success
def recovery : Stmt := RootCode.rewrite Stages.recovery
def advance : Stmt := RootCode.rewrite Stages.advance

theorem success_shape : success = .seq AttributeCode.attributes RootNewlineCode.newline := rfl
theorem recovery_tasks (a : EntryInput) : RootCode.stageTasks a (.recovery base) =
    .stmt recovery :: .stmt advance :: RootCode.marker base a.n := rfl

end SInline.RootSuccessCode
