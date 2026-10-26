import S4Shape.Rewrite
import ShapeRewrite
import Validator.Lower.FragmentV1Alloc.Snapshots

-- @ref LLP 0002.003#118-s4-the-route — pin the measured no-inline constructor independently of the frozen program.
namespace S4Shape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 0

def shapeProgram : Program := Rewrite.shape "all-no-inline"

theorem port_eq_export : shapeProgram = _root_.shape "all-no-inline" := by snapshot_rfl

theorem shape_pool_names : shapeProgram.constants.map (·.name) =
    ["$threshold", "$shapeClassTable", "$shapeLetterTable"] := by snapshot_rfl

theorem frozen_pool_names : lexerS3.constants.map (·.name) = ["$threshold"] := by snapshot_rfl

#print axioms port_eq_export
end S4Shape
