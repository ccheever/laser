import S4Shape.V2.Attempt
import S4Shape.V2.EntryAssembly
import S4Shape.V2.Frame
import S4Shape.V2.Placement
import Validator.S3
import Lean

/-!
[observed] Session-2 handoff audit. Every imported V2 result here is closed,
including the conditional canonical assembly; remaining work is explicit row
parameters. This is the sibling package's existing audit role, not a new gate.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit canonical theorem types and actual dependency cones.
-/
namespace S4Shape.V2.Audit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

example : StaticRows → SemanticRows →
    Validator.Showcase.FragmentV1.Refines Validator.Showcase.FragmentV1.lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let closed := #[``S4Shape.V2.port_eq_export,``S4Shape.V2.constants_eq,``S4Shape.V2.entry_eq,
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
  logInfo m!"V2 canonical audit: {closed.size} result cones and 27 encoding blocks; zero admissions; 9 explicit residual row parameters."

#print axioms S4Shape.V2.lexer_shape_refines_of_rows
#print axioms S4Shape.V2.emit_refines
#print axioms S4Shape.V2.ident_refines
#print axioms S4Shape.V2.allocation_fits
#print axioms S4Shape.V2.shape_compatible
#print axioms S4Shape.V2.shape_coverage
#print axioms S4Shape.V2.shape_placement
#print axioms Validator.S3.lexer_encoded_refines
end S4Shape.V2.Audit
