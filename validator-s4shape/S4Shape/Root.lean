import S4Shape.Root.Progress
import S4Shape.Root.Values
import S4Shape.Root.Memory
import S4Shape.Scan

-- @ref LLP 0002.003#118-s4-the-route — independently owned session-1 refinement row.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

theorem root_refines : RootRefines :=
  root_function_assembly (root_progress emit_refines scan_refines)
    (root_values emit_refines scan_refines) (root_memory emit_refines scan_refines)

end S4Shape
