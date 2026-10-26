import S4Shape.V2.Entry
import S4Shape.V2.Attempt
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge the paired-entry row from existing compilation evidence, preserving canonical Refines.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

/-- The canonical assembly now needs only compilation, its certificate and the
six scan/root semantic rows. Paired entry adds no independent hypothesis. -/
theorem lexer_shape_refines_of_entry_rows
    (compiled : compiler.compile shapeProgram = .ok shapeImage)
    (certificate : Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage)
    (semantic : SemanticRows) : Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows ⟨compiled,certificate,entry_transport_of_compile compiled⟩ semantic

open Lean Elab Command in
run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let closed := #[``S4Shape.V2.EntryProof.allocated_roots,``S4Shape.V2.EntryProof.ready_two,
    ``S4Shape.V2.EntryProof.prepared_start,``S4Shape.V2.EntryProof.root_local_checks,
    ``S4Shape.V2.EntryProof.prepared_pools,``S4Shape.V2.frozen_prepared,
    ``S4Shape.V2.variant_prepared,``S4Shape.V2.prepared_pair,
    ``S4Shape.V2.entry_transport,``S4Shape.V2.entry_transport_of_compile,
    ``S4Shape.V2.lexer_shape_refines_of_entry_rows]
  for name in closed do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
  logInfo m!"V2 entry transport: {closed.size} result cones; zero admissions; paired entry derived from compilation."

#print axioms entry_transport
#print axioms entry_transport_of_compile
#print axioms lexer_shape_refines_of_entry_rows
end S4Shape.V2
