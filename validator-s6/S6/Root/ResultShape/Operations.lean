import S6.Root.ResultShape.Syntax

/-!
[inferred] Successful generic source operations establish their value shape.
-- @ref LLP 0002.003.001#8-the-s6-pilot — recover source constructors independently of flattened returns.
-/
namespace S6.Root.ResultShape
open Validator.Showcase.FragmentV1 S6.Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {m : Machine} {result : Surface.EvalM Val}

def SafeMachine (root : Tag) (m : Machine) : Prop := Safe root m.control m.stack

theorem accept_any (stack : ExprStack root mode .any m.stack) : SafeMachine root (m.accept result) := by
  cases result with
  | error e => exact .failed
  | ok v => exact .value (tag := .any) True.intro stack

end S6.Root.ResultShape
