import S4Shape.FunctionSplit
import S4Shape.Effects

-- @ref LLP 0002.003#118-s4-the-route — independently owned session-1 refinement row.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

theorem scan_memory (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := by sorry

end S4Shape
