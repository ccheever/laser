import S4Shape.V2.ScanMemory.Assembly
import S4Shape.V2.ScanMemory.Surface

-- @ref LLP 0002.003#118-s4-the-route — preserve the exact scan_memory row, with explicit residual subrows.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- Conditional assembly: the three smaller scan-memory rows remain explicit. -/
theorem scan_memory (rows : ScanMemory.Rows) (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  ScanMemory.assemble rows emit ident

#print axioms scan_memory
end S4Shape.V2
