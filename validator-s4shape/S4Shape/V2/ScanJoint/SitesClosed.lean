import S4Shape.V2.ScanJoint.SitesEmitExecution

-- @ref LLP 0002.003#118-s4-the-route — close every canonical scan row from actual frozen-source call admissions and literal V2 executions; only the independently owned root rows remain.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

 theorem scan_refines : ScanRefines := scan_refines_of_emit_execution Emit.execution

 theorem scan_progress : Completes LaserFragment.fn_934 shapeScan ScanPre :=
  scanProgress (execution_rows Emit.execution) emit_refines ident_refines

 theorem scan_values : ValuesAgree LaserFragment.fn_934 shapeScan ScanPre :=
  scanValues (execution_rows Emit.execution) emit_refines ident_refines

 theorem scan_memory : MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  scanMemory (execution_rows Emit.execution) emit_refines ident_refines

 theorem scan_stores : ScanMemory.StoreTracesMatch :=
  scanStoreTraces (execution_rows Emit.execution) emit_refines ident_refines

 theorem canonical_refines_of_root_rows
    (rootProgress : EmitRefines → ScanRefines → RootCompletes)
    (rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees) : Refines lexerS3 shapeImage.toArtifact :=
  canonical_refines_of_emit_execution Emit.execution rootProgress rootMemory

#print axioms scan_refines
#print axioms scan_progress
#print axioms scan_values
#print axioms scan_memory
#print axioms scan_stores
#print axioms canonical_refines_of_root_rows
end S4Shape.V2.ScanJoint.Sites
