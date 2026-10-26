import S4Shape.V2.CheckedCompilation
import S4Shape.V2.Ingress
import S4Shape.V2.Emit
import S4Shape.V2.Ident
import S4Shape.V2.EntryShape
import S4Shape.V2.Contract
import S4Shape.V2.Compatibility
import S4Shape.V2.Image
import S4Shape.V2.Composition
import S4Shape.V2.FunctionSplit
import S4Shape.V2.RootSplit
import S4Shape.V2.Entry
import S4Shape.V2.RootValues
import S4Shape.Effects
import S4Shape.Assembly

/-!
[inferred] Canonical session-2 split. Unclosed rows are explicit hypotheses;
there are no admitted declarations and no parameter-free headline yet.
-- @ref LLP 0002.003#115-for-ccheever — retain the frozen Refines claim throughout shape search.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

structure SemanticRows : Prop where
  scanProgress : EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre
  scanValues : EmitRefines → IdentRefines → ValuesAgree LaserFragment.fn_934 shapeScan ScanPre
  scanMemory : EmitRefines → IdentRefines → MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable
  rootProgress : EmitRefines → ScanRefines → RootCompletes
  rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees

structure StaticRows : Prop where
  compiles : compiler.compile shapeProgram = .ok shapeImage
  certificate : Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage

theorem scan_refines_of_rows (rows : SemanticRows) : ScanRefines :=
  function_assembly _ _ _ scanWritesFor scanMutable
    (rows.scanProgress emit_refines ident_refines) (rows.scanValues emit_refines ident_refines)
    (rows.scanMemory emit_refines ident_refines)

theorem root_refines_of_rows (rows : SemanticRows) : RootRefines :=
  root_function_assembly_of_progress_memory
    (rows.rootProgress emit_refines (scan_refines_of_rows rows))
    (rows.rootMemory emit_refines (scan_refines_of_rows rows))

/-- Proved assembly for the requested canonical headline. All remaining goals
are visible parameters, rather than axioms or admissions in its dependency cone. -/
theorem lexer_shape_refines_of_static_rows (static : StaticRows) (semantic : SemanticRows) :
    Refines lexerS3 shapeImage.toArtifact := by
  have compiled := compiles_with_of_compile static.compiles
  obtain ⟨complete,observations⟩ := substitution_and_composition (entry_transport_of_compile static.compiles)
    (root_refines_of_rows semantic)
  exact canonical_transport shapeImage.toArtifact
    (lowering_assembly shapeProgram shapeAllocation shapeImage (program_contract_of_compile static.compiles) compiled
      static.certificate complete (shape_ingress static.compiles static.certificate) variant_coverage) observations

/-- All static evidence is closed on the canonical literal program/image. -/
theorem static_rows : StaticRows := ⟨shape_compiles,shape_certificate⟩

/-- The canonical assembly now has only the five semantic row families. -/
theorem lexer_shape_refines_of_rows (semantic : SemanticRows) :
    Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_static_rows static_rows semantic

#print axioms scan_refines_of_rows
#print axioms root_refines_of_rows
#print axioms lexer_shape_refines_of_rows
end S4Shape.V2
