import SInline.QuoteChecks
import SInline.CodeContext
import S4Shape.V2.RootMemory.InitialExecution

-- @ref LLP 0002.003#118-s4-the-route — retain the old stage boundaries and map only their changed call statements.
namespace SInline.RootCode
open Validator Showcase.FragmentV1
open S4Shape.V2.RootMemory
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 def rewrite := _root_.inlineBody S4Shape.V2.shapeProgram.functions
 def outer : Stmt := rewrite Stages.outer
 def eof : Stmt := rewrite Stages.eof
 def prep : Stmt := rewrite Stages.prep
 def body : Stmt := rewrite Stages.body
 def outerRest : List Task := (Stages.outerRest).map (CodeContext.task rewrite)
 def headTasks (previous : Option (List Nat)) : List Task :=
   (Stages.headTasks previous).map (CodeContext.task rewrite)
 def stageTasks (a : EntryInput) (stage : Stages.Stage) : List Task :=
   (Stages.variantTasks a stage).map (CodeContext.task rewrite)

 def lineTail : Stmt := rewrite Stages.lineTail
 def marker (base n : Nat) : List Task := (Stages.marker base n).map (CodeContext.task rewrite)

 theorem outer_shape : outer = .while prep Stages.condition Stages.annotation body := rfl
 theorem return_setup : rewrite Return.setup = Return.setup := rfl
 theorem body_shape : inlineRoot.body = .seq InitialScalar.first (.seq InitialScalar.second
    (.seq InitialScalar.stores (.seq (.seq InitialScalar.consumed (.seq outer eof)) Return.setup))) := by
   rw [inline_root_body]
   rfl
 theorem outer_rest_shape : outerRest = [.stmt eof,.stmt Return.setup] := rfl

 theorem head_shape (previous : Option (List Nat)) : headTasks previous =
    .loopHead prep Stages.condition Stages.annotation body previous::[.stmt eof,.stmt Return.setup] := by
   rw [headTasks,Stages.headTasks,Stages.outerRest]
   rfl

#print axioms body_shape
end SInline.RootCode
