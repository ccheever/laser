import S4Shape.Scan.Progress
import S4Shape.Scan.Values
import S4Shape.Scan.Memory
import S4Shape.Emit
import S4Shape.Ident

-- @ref LLP 0002.003#118-s4-the-route — independently owned session-1 refinement row.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

theorem scan_refines : ScanRefines :=
  function_assembly _ _ _ scanWritesFor scanMutable
    (scan_progress emit_refines ident_refines) (scan_values emit_refines ident_refines)
    (scan_memory emit_refines ident_refines)

end S4Shape
