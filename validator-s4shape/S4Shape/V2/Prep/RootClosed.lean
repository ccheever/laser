import S4Shape.V2.Prep.RootInitCoverage
import S4Shape.V2.Prep.RootPhysicalCoverage
import S4Shape.V2.Prep.RootSnapshotCoverage
import S4Shape.V2.Prep.RootIndentationCoverage
import S4Shape.V2.Prep.RootRecoveryCoverage
import S4Shape.V2.Prep.RootStructuralCoverage

-- @ref LLP 0002.003#118-s4-the-route — discharge all four root source rows and literal V2-lite root call sites from the closed shared S3 outer-loop coverage.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 65536

theorem root_closed_stage_rows : RootStageResourceRows :=
  ⟨root_initialization_resources,root_physical_resources,root_snapshot_resources,
    root_indentation_resources,root_recovery_resources,root_structural_resources⟩

theorem root_source_resources_closed : RootSourceResources :=
  root_source_resources_of_stage_rows root_closed_stage_rows

theorem root_trimmed_source_row_closed :
    SourceSiteRow LaserFragment.fn_935 RootPre "trimmed_end" (SizeSiteFacts .trim LaserFragment.fn_935 []) :=
  root_source_resources_closed.trimmed

theorem root_declaration_source_row_closed :
    SourceSiteRow LaserFragment.fn_935 RootPre "declaration" (SizeSiteFacts .declaration LaserFragment.fn_935 []) :=
  root_source_resources_closed.declaration

theorem root_scan_source_row_closed :
    SourceSiteRow LaserFragment.fn_935 RootPre "scan_line" ScanSiteFacts :=
  root_source_resources_closed.scan

theorem root_emit_source_row_closed :
    SourceSiteRow LaserFragment.fn_935 RootPre "emit" (fun a entry c => EmitSiteFacts .root a entry c (rootWrites a)) :=
  root_source_resources_closed.emit

theorem root_source_callers_equal (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame) : c.callers = entry.callers := by
  have empty : entry.callers = [] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  exact (root_source_callers pre reached same).trans empty.symm

theorem root_emit_occurrence_rows_closed (occurrence : RootEmitSite) : RootEmitSourceRow occurrence := by
  intro a entry c count pre reached same rest pending
  have callers := root_source_callers_equal pre reached same
  cases occurrence <;> exact root_emit_source_row_closed a entry c count pre reached same callers _ _ _ _ pending

theorem root_snapshot_emit_source_row_closed : RootEmitSourceRow .snapshot := root_emit_occurrence_rows_closed .snapshot

theorem root_push_emit_source_row_closed : RootEmitSourceRow .push := root_emit_occurrence_rows_closed .push

theorem root_pop_emit_source_row_closed : RootEmitSourceRow .pop := root_emit_occurrence_rows_closed .pop

theorem root_newline_emit_source_row_closed : RootEmitSourceRow .newline := root_emit_occurrence_rows_closed .newline

theorem root_eof_dedent_source_row_closed : RootEmitSourceRow .eofDedent := root_emit_occurrence_rows_closed .eofDedent

theorem root_other_emit_resources_closed : RootOtherEmitResources :=
  root_other_emit_of_occurrence_rows root_snapshot_emit_source_row_closed root_push_emit_source_row_closed
    root_pop_emit_source_row_closed root_newline_emit_source_row_closed root_eof_dedent_source_row_closed

theorem root_prepared_rows_closed (interface : SameInterface q) (lookups : PreparedLookups q) :
    PreparedSiteRows q LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_prepared_rows_of_resources interface lookups root_source_resources_closed

theorem root_call_sites_closed (interface : SameInterface q) (lookups : PreparedLookups q) :
    CallSites q (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_of_resources interface lookups root_source_resources_closed

theorem lite_root_call_sites_closed :
    CallSites Lite.program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_closed Lite.interface lite_prepared_lookups

theorem lite_call_sites_of_scan_resources (scan : ScanSourceResources) :
    CallSites Lite.program vendorRow (Sync (fun _ _ _ => False) []) Bool
      (vendorCallees V2.shapeIdent) (fun _ => True) ∧
    CallSites Lite.program Lite.scanRow (Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) ∧
    CallSites Lite.program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  lite_call_sites_of_resources scan root_source_resources_closed

#print axioms root_source_resources_closed
#print axioms root_trimmed_source_row_closed
#print axioms root_declaration_source_row_closed
#print axioms root_scan_source_row_closed
#print axioms root_emit_source_row_closed
#print axioms root_emit_occurrence_rows_closed
#print axioms root_other_emit_resources_closed
#print axioms root_prepared_rows_closed
#print axioms lite_root_call_sites_closed
#print axioms lite_call_sites_of_scan_resources
end S4Shape.Callee
