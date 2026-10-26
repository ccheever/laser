import S4Shape.V2.Prep.Activation
import S4Shape.V2.Prep.AfterTarget
import S4Shape.V2.Prep.AllocationCuts
import S4Shape.V2.Prep.Assemblies
import S4Shape.V2.Prep.AtEntry
import S4Shape.V2.Prep.AtSource
import S4Shape.V2.Prep.AugmentSites
import S4Shape.V2.Prep.BorrowedSites
import S4Shape.V2.Prep.Borrows
import S4Shape.V2.Prep.ByteRows
import S4Shape.V2.Prep.ByteSites
import S4Shape.V2.Prep.CallOccurrences
import S4Shape.V2.Prep.CallShapes
import S4Shape.V2.Prep.CellMap
import S4Shape.V2.Prep.DeclarationCall
import S4Shape.V2.Prep.DeclarationEntry
import S4Shape.V2.Prep.EmitCall
import S4Shape.V2.Prep.EmitEntry
import S4Shape.V2.Prep.EmitParent
import S4Shape.V2.Prep.EmitPolicy
import S4Shape.V2.Prep.EmitReady
import S4Shape.V2.Prep.EndpointCall
import S4Shape.V2.Prep.EofScalar
import S4Shape.V2.Prep.EpochAdmission
import S4Shape.V2.Prep.FlowAfterTarget
import S4Shape.V2.Prep.FlowSyntax
import S4Shape.V2.Prep.FlowTailSyntax
import S4Shape.V2.Prep.Footprints
import S4Shape.V2.Prep.HeadSyntax
import S4Shape.V2.Prep.IdentCall
import S4Shape.V2.Prep.IdentEntry
import S4Shape.V2.Prep.Inputs
import S4Shape.V2.Prep.InvariantSites
import S4Shape.V2.Prep.Lookups
import S4Shape.V2.Prep.NumberCall
import S4Shape.V2.Prep.NumberEntry
import S4Shape.V2.Prep.OuterSteps
import S4Shape.V2.Prep.OuterSuffix
import S4Shape.V2.Prep.PolicySyntax
import S4Shape.V2.Prep.PunctEntry
import S4Shape.V2.Prep.PunctSource
import S4Shape.V2.Prep.Readonly
import S4Shape.V2.Prep.ResourceRows
import S4Shape.V2.Prep.Resources
import S4Shape.V2.Prep.ReturnSyntax
import S4Shape.V2.Prep.RootDeclarationCheckpoint
import S4Shape.V2.Prep.RootEmitCurrent
import S4Shape.V2.Prep.RootEmitOccurrences
import S4Shape.V2.Prep.RootEmitOrigins
import S4Shape.V2.Prep.RootEmitRows
import S4Shape.V2.Prep.RootEofCheckpoint
import S4Shape.V2.Prep.RootEofDedentCheckpoint
import S4Shape.V2.Prep.RootEofDedentSource
import S4Shape.V2.Prep.RootEofGate
import S4Shape.V2.Prep.RootEofSource
import S4Shape.V2.Prep.RootEofSyntax
import S4Shape.V2.Prep.RootFirstTrim
import S4Shape.V2.Prep.RootFrozen
import S4Shape.V2.Prep.RootNewlineCheckpoint
import S4Shape.V2.Prep.RootPopEmitCheckpoint
import S4Shape.V2.Prep.RootPushEmitCheckpoint
import S4Shape.V2.Prep.RootResources
import S4Shape.V2.Prep.RootScalar
import S4Shape.V2.Prep.RootScanBoundary
import S4Shape.V2.Prep.RootScanCheckpoint
import S4Shape.V2.Prep.RootScanSource
import S4Shape.V2.Prep.RootSnapshotEmitCheckpoint
import S4Shape.V2.Prep.RootTrimCheckpoint
import S4Shape.V2.Prep.ScalarEntry
import S4Shape.V2.Prep.ScanCall
import S4Shape.V2.Prep.ScanEmitCheckpoint
import S4Shape.V2.Prep.ScanEmitSource
import S4Shape.V2.Prep.ScanEndpointCheckpoint
import S4Shape.V2.Prep.ScanEntry
import S4Shape.V2.Prep.ScanNumberCheckpoint
import S4Shape.V2.Prep.ScanPolicy
import S4Shape.V2.Prep.ScanTemplateCheckpoint
import S4Shape.V2.Prep.ScopeInvariant
import S4Shape.V2.Prep.SiteData
import S4Shape.V2.Prep.SizeSites
import S4Shape.V2.Prep.Source
import S4Shape.V2.Prep.SourceAssembly
import S4Shape.V2.Prep.SourceByteRows
import S4Shape.V2.Prep.SourceFamilies
import S4Shape.V2.Prep.SourcePrepared
import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.Syntax
import S4Shape.V2.Prep.TailSyntax
import S4Shape.V2.Prep.TemplateCall
import S4Shape.V2.Prep.TemplateEntry
import S4Shape.V2.Prep.TrimCall
import S4Shape.V2.Prep.TrimEntry
import S4Shape.V2.Prep.VendorClosed
import S4Shape.V2.Prep.VendorEntry
import S4Shape.V2.Prep.VendorPrefix
import S4Shape.V2.Prep.VendorSites
import S4Shape.V2.Prep.VendorSource
import S4Shape.V2.Prep.VendorSyntax
import S4Shape.V2.Prep.WritingSites
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit every recovered and resumed prepared-site definition and theorem cone.
namespace S4Shape.Callee.PreparedSiteAudit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

run_cmd do
  let modules := #[
    `S4Shape.V2.Prep.Activation,
    `S4Shape.V2.Prep.AfterTarget,
    `S4Shape.V2.Prep.AllocationCuts,
    `S4Shape.V2.Prep.Assemblies,
    `S4Shape.V2.Prep.AtEntry,
    `S4Shape.V2.Prep.AtSource,
    `S4Shape.V2.Prep.AugmentSites,
    `S4Shape.V2.Prep.BorrowedSites,
    `S4Shape.V2.Prep.Borrows,
    `S4Shape.V2.Prep.ByteRows,
    `S4Shape.V2.Prep.ByteSites,
    `S4Shape.V2.Prep.CallOccurrences,
    `S4Shape.V2.Prep.CallShapes,
    `S4Shape.V2.Prep.CellMap,
    `S4Shape.V2.Prep.DeclarationCall,
    `S4Shape.V2.Prep.DeclarationEntry,
    `S4Shape.V2.Prep.EmitCall,
    `S4Shape.V2.Prep.EmitEntry,
    `S4Shape.V2.Prep.EmitParent,
    `S4Shape.V2.Prep.EmitPolicy,
    `S4Shape.V2.Prep.EmitReady,
    `S4Shape.V2.Prep.EndpointCall,
    `S4Shape.V2.Prep.EofScalar,
    `S4Shape.V2.Prep.EpochAdmission,
    `S4Shape.V2.Prep.FlowAfterTarget,
    `S4Shape.V2.Prep.FlowSyntax,
    `S4Shape.V2.Prep.FlowTailSyntax,
    `S4Shape.V2.Prep.Footprints,
    `S4Shape.V2.Prep.HeadSyntax,
    `S4Shape.V2.Prep.IdentCall,
    `S4Shape.V2.Prep.IdentEntry,
    `S4Shape.V2.Prep.Inputs,
    `S4Shape.V2.Prep.InvariantSites,
    `S4Shape.V2.Prep.Lookups,
    `S4Shape.V2.Prep.NumberCall,
    `S4Shape.V2.Prep.NumberEntry,
    `S4Shape.V2.Prep.OuterSteps,
    `S4Shape.V2.Prep.OuterSuffix,
    `S4Shape.V2.Prep.PolicySyntax,
    `S4Shape.V2.Prep.PunctEntry,
    `S4Shape.V2.Prep.PunctSource,
    `S4Shape.V2.Prep.Readonly,
    `S4Shape.V2.Prep.ResourceRows,
    `S4Shape.V2.Prep.Resources,
    `S4Shape.V2.Prep.ReturnSyntax,
    `S4Shape.V2.Prep.RootDeclarationCheckpoint,
    `S4Shape.V2.Prep.RootEmitCurrent,
    `S4Shape.V2.Prep.RootEmitOccurrences,
    `S4Shape.V2.Prep.RootEmitOrigins,
    `S4Shape.V2.Prep.RootEmitRows,
    `S4Shape.V2.Prep.RootEofCheckpoint,
    `S4Shape.V2.Prep.RootEofDedentCheckpoint,
    `S4Shape.V2.Prep.RootEofDedentSource,
    `S4Shape.V2.Prep.RootEofGate,
    `S4Shape.V2.Prep.RootEofSource,
    `S4Shape.V2.Prep.RootEofSyntax,
    `S4Shape.V2.Prep.RootFirstTrim,
    `S4Shape.V2.Prep.RootFrozen,
    `S4Shape.V2.Prep.RootNewlineCheckpoint,
    `S4Shape.V2.Prep.RootPopEmitCheckpoint,
    `S4Shape.V2.Prep.RootPushEmitCheckpoint,
    `S4Shape.V2.Prep.RootResources,
    `S4Shape.V2.Prep.RootScalar,
    `S4Shape.V2.Prep.RootScanBoundary,
    `S4Shape.V2.Prep.RootScanCheckpoint,
    `S4Shape.V2.Prep.RootScanSource,
    `S4Shape.V2.Prep.RootSnapshotEmitCheckpoint,
    `S4Shape.V2.Prep.RootTrimCheckpoint,
    `S4Shape.V2.Prep.ScalarEntry,
    `S4Shape.V2.Prep.ScanCall,
    `S4Shape.V2.Prep.ScanEmitCheckpoint,
    `S4Shape.V2.Prep.ScanEmitSource,
    `S4Shape.V2.Prep.ScanEndpointCheckpoint,
    `S4Shape.V2.Prep.ScanEntry,
    `S4Shape.V2.Prep.ScanNumberCheckpoint,
    `S4Shape.V2.Prep.ScanPolicy,
    `S4Shape.V2.Prep.ScanTemplateCheckpoint,
    `S4Shape.V2.Prep.ScopeInvariant,
    `S4Shape.V2.Prep.SiteData,
    `S4Shape.V2.Prep.SizeSites,
    `S4Shape.V2.Prep.Source,
    `S4Shape.V2.Prep.SourceAssembly,
    `S4Shape.V2.Prep.SourceByteRows,
    `S4Shape.V2.Prep.SourceFamilies,
    `S4Shape.V2.Prep.SourcePrepared,
    `S4Shape.V2.Prep.SourceSyntax,
    `S4Shape.V2.Prep.Syntax,
    `S4Shape.V2.Prep.TailSyntax,
    `S4Shape.V2.Prep.TemplateCall,
    `S4Shape.V2.Prep.TemplateEntry,
    `S4Shape.V2.Prep.TrimCall,
    `S4Shape.V2.Prep.TrimEntry,
    `S4Shape.V2.Prep.VendorClosed,
    `S4Shape.V2.Prep.VendorEntry,
    `S4Shape.V2.Prep.VendorPrefix,
    `S4Shape.V2.Prep.VendorSites,
    `S4Shape.V2.Prep.VendorSource,
    `S4Shape.V2.Prep.VendorSyntax,
    `S4Shape.V2.Prep.WritingSites]
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut definitions : Nat := 0
  let mut theorems : Nat := 0
  for (name,info) in env.constants.toList do
    let ours := match env.getModuleIdxFor? name with
      | some index => modules.contains env.header.moduleNames[index.toNat]!
      | none => false
    if ours then
      match info with
      | .axiomInfo _ => throwError "prepared-site axiom: {name}"
      | .thmInfo _ | .defnInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
        match info with
        | .thmInfo _ => theorems := theorems+1
        | _ => definitions := definitions+1
      | _ => pure ()
  logInfo m!"Prepared-site audit: {modules.size} modules, {theorems} theorem cones, {definitions} definition cones; zero admissions and only the standard three axioms."

#print axioms prepared_entry_of_sync
#print axioms emit_prepared_pair_of_sync
#print axioms scan_prepared_pair_of_sync
#print axioms vendor_call_sites_of_ident_source
#print axioms root_call_sites_of_source
#print axioms scan_call_sites_of_source
#print axioms lite_prepared_rows
#print axioms sync_flow_call_syntax
#print axioms vendor_call_sites
#print axioms lite_vendor_refines_of_internal
#print axioms root_final_emit_source
#print axioms root_final_emit_prepared_site
#print axioms root_call_sites_of_other_emit
#print axioms root_call_sites_of_resources
#print axioms scan_call_sites_of_resources
#print axioms scan_emit_checkpoint
#print axioms root_scan_source_row
#print axioms root_emit_source_row_of_context_origins
#print axioms root_call_sites_of_origins
#print axioms scan_call_sites_of_emit_origins
#print axioms lite_call_sites_of_resources
#print axioms allocating_calls_same_no_allocation_epoch
#print axioms lite_vendor_prepared_rows
#print axioms lite_vendor_call_sites
#print axioms lite_vendor_refines_of_ordinary_source
#print axioms root_first_trim_original_prepared
#print axioms root_first_trim_prepared_site
#print axioms root_first_trim_callee_reachable
#print axioms lite_prepared_rows_of_resources
end S4Shape.Callee.PreparedSiteAudit
