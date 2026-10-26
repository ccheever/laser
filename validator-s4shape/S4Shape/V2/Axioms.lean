import S4Shape.V2.Headline
import S4Shape.V2.QuoteChecks
import S4Shape.V2.Scan.Axioms
import S4Shape.V2.ScanMemory.Axioms
import S4Shape.V2.ScanValues
import S4Shape.V2.Root.ProgressAudit
import S4Shape.V2.Root.ProgressReplayAudit
import S4Shape.V2.Root.ProgressFrame
import S4Shape.V2.RootMemory
import S4Shape.V2.EntryAssembly
import S4Shape.V2.Frame
import S4Shape.V2.Placement
import Validator.S3
import Lean

/-!
[observed] The canonical literal program has closed compilation/certificate
proofs. The headline closes all five semantic row families. This
extends the existing package audit with static and merged row results.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit canonical theorem types and actual dependency cones.
-/
namespace S4Shape.V2.Audit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

example : SemanticRows →
    Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows

example : Validator.Lower.FragmentV1Alloc.compiler.compile shapeProgram = .ok shapeImage := shape_compiles

example : Validator.Lower.FragmentV1.Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage :=
  shape_certificate

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  for name in #[``S4Shape.V2.literalEmit,``S4Shape.V2.literalIdent,
      ``S4Shape.V2.literalScan,``S4Shape.V2.literalRoot] do
    let .defnInfo info ← getConstInfo name
      | throwError "{name}: expected a literal function definition"
    unless info.value.isAppOf ``Validator.Showcase.FragmentV1.Function.mk do
      throwError "{name}: expected a quoted Function constructor"
  let closed := #[``S4Shape.V2.lexer_shape_refines,``S4Shape.V2.semantic_rows,
    ``S4Shape.V2.RootJoint.root_progress,``S4Shape.V2.RootJoint.root_memory,
    ``S4Shape.V2.RootJoint.direct_rows,``S4Shape.V2.caller_normal_forms,``S4Shape.V2.compilation_program_eq,
    ``S4Shape.V2.compilation_allocation_eq,``S4Shape.V2.shape_validated,
    ``S4Shape.V2.shape_allocation_checked,``S4Shape.V2.shape_lowered_exact,
    ``S4Shape.V2.shape_resolved_exact,``S4Shape.V2.shape_compilation_rows,
    ``S4Shape.V2.shape_compiles,``S4Shape.V2.shape_certificate,``S4Shape.V2.static_rows,
    ``S4Shape.V2.ScanProgress.code_rows,``S4Shape.V2.ScanProgress.scan_spine,
    ``S4Shape.V2.ScanProgress.body_shape,``S4Shape.V2.ScanProgress.outer_shape,
    ``S4Shape.V2.ScanProgress.annotation_eq,``S4Shape.V2.ScanProgress.cursor_decl,
    ``S4Shape.V2.ScanMemory.scan_surface,``S4Shape.V2.scan_progress_of_rows,
    ``S4Shape.V2.scan_memory,``S4Shape.V2.ScanValues.unchanged_function,
    ``S4Shape.V2.scan_values_of_rows,``S4Shape.V2.scan_values_of_memory,``S4Shape.V2.scan_values,
    ``S4Shape.V2.RootProgress.root_progress_of_replay_rows,
    ``S4Shape.V2.RootProgress.source_complete_of_started_root,
    ``S4Shape.V2.RootMemory.root_memory_of_rows,``S4Shape.V2.RootMemory.variant_entry_prepared,
    ``S4Shape.V2.RootProgress.shape_root_name,``S4Shape.V2.RootMemory.shape_root_results,
    ``S4Shape.V2.constants_eq,``S4Shape.V2.entry_eq,
    ``S4Shape.V2.regions_eq,``S4Shape.V2.initialized_eq,``S4Shape.V2.input_contract_eq,
    ``S4Shape.V2.machine_entry_eq,``S4Shape.V2.artifact_entry_iff,
    ``S4Shape.V2.canonical_transport,``S4Shape.V2.coverage_of_compatible,
    ``S4Shape.V2.emit_refines,``S4Shape.V2.ident_refines,``S4Shape.V2.variant_ident_exact,
    ``S4Shape.V2.IdentProof.ident_body,``S4Shape.V2.IdentProof.ident_locals,
    ``S4Shape.V2.IdentProof.range_body_exec,``S4Shape.V2.IdentProof.range_loop_exact,
    ``S4Shape.V2.IdentProof.range_function_run,``S4Shape.V2.IdentProof.variant_at,
    ``S4Shape.V2.substitution_and_composition,``S4Shape.V2.function_assembly,
    ``S4Shape.V2.root_function_assembly,``S4Shape.V2.entry_shape,
    ``S4Shape.V2.program_contract_of_checks,``S4Shape.V2.program_contract_of_compile,
    ``S4Shape.V2.shape_compiles_of_rows,``S4Shape.V2.shape_layout_resolved,``S4Shape.V2.shape_no_lanes,
    ``S4Shape.V2.entry_start_memory,``S4Shape.V2.shape_ingress,``S4Shape.V2.allocation_fits,
    ``S4Shape.V2.contractual_frame_fits,``S4Shape.V2.shape_compatible,
    ``S4Shape.V2.shape_coverage,``S4Shape.V2.variant_coverage,
    ``S4Shape.V2.shape_encoded,``S4Shape.V2.image_decode_prefix,
    ``S4Shape.V2.shape_placement,``S4Shape.V2.image_frame_bytes,
    ``S4Shape.V2.image_frame_align,``S4Shape.V2.lexer_shape_refines_of_rows,
    ``S4Shape.V2.entry_transport,``S4Shape.V2.entry_transport_of_compile,
    ``S4Shape.V2.lexer_shape_refines_of_entry_rows,
    ``S4Shape.V2.root_values_of_memory,``S4Shape.V2.root_values,
    ``S4Shape.V2.root_function_assembly_of_progress_memory,
    ``Validator.S3.lexer_encoded_refines,``Validator.S3.lexer_arm64_run,``Validator.S3.lexer_abi]
  for name in closed do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
  for i in [:27] do
    let suffix := if i < 10 then s!"0{i}" else toString i
    let name := Name.str `S4Shape.V2.Encoding s!"encoded{suffix}"
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
  logInfo m!"V2 canonical audit: {closed.size} result cones and 27 encoding blocks; zero admissions; unconditional headline; all semantic and static rows closed."

#print axioms S4Shape.V2.lexer_shape_refines
#print axioms S4Shape.V2.lexer_shape_refines_of_rows
#print axioms S4Shape.V2.emit_refines
#print axioms S4Shape.V2.ident_refines
#print axioms S4Shape.V2.allocation_fits
#print axioms S4Shape.V2.shape_compatible
#print axioms S4Shape.V2.shape_coverage
#print axioms S4Shape.V2.shape_placement
#print axioms Validator.S3.lexer_encoded_refines
end S4Shape.V2.Audit
