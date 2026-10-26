import S4Shape.V2.Root.ProgressLiteralAssembly
import S4Shape.V2.Root.ProgressLiteralEof
import S4Shape.V2.Root.ProgressLiteralPhysical

/-!
[inferred] The initialization and scalar return are closed; EOF after a refusal
is closed. Only the six named body regions remain as explicit hypotheses.
-- @ref LLP 0002.003#118-s4-the-route — keep the canonical row conditional exactly on the remaining literal replay work.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1

structure BodyRows : Prop where
  physicalFront : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → PhysicalFrontReplay af av
  snapshot : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → SnapshotReplay af av
  indentationScan : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → IndentationScanReplay af av
  recovery : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → RecoveryReplay af av
  structural : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → StructuralReplay af av
  eofEnabled : EmitRefines → ScanRefines → ∀ af av, ReplayContext af av → EofEnabledReplay af av

def region_rows_of_body (rows : BodyRows) : RegionRows where
  initialStores := initial_stores_replay
  physical := fun emit scan af av context => physical_replay_of_front af av (rows.physicalFront emit scan af av context)
  snapshot := rows.snapshot
  indentationScan := rows.indentationScan
  recovery := rows.recovery
  structural := rows.structural
  eof := fun emit scan af av context => eof_replay_of_enabled af av (rows.eofEnabled emit scan af av context)

theorem certified_replay_of_body (rows : BodyRows) : EmitRefines → ScanRefines → CertifiedReplay :=
  certified_replay_of_regions (region_rows_of_body rows)

theorem replay_rows_of_body (rows : BodyRows) : Rows :=
  replay_rows_of_certified (certified_replay_of_body rows)

/-- Exact replacement for SemanticRows.rootProgress when the remaining body
rows are supplied. This is not an unconditional root progress theorem. -/
theorem root_progress_of_body (rows : BodyRows) : EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_certified_replay (certified_replay_of_body rows)

#print axioms region_rows_of_body
#print axioms certified_replay_of_body
#print axioms root_progress_of_body
end S4Shape.V2.RootProgress.Literal
