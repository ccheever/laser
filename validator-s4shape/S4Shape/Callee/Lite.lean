import S4Shape.Callee.LiteProgram
import S4Shape.Callee.Sync
import S4Shape.Callee.HelperRows
import S4Shape.Callee.Emit
import S4Shape.Callee.Ident
import S4Shape.Callee.Root

-- @ref LLP 0002.003#118-s4-the-route — V2-lite row assembly, retaining unchanged scan/root and exposing every unclosed local sub-row.
namespace S4Shape.Callee.Lite
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem emit_refines : EmitRefines program V2.shapeEmit := EmitProof.emit_refines program interface
theorem ident_refines : IdentRefines program V2.shapeIdent :=
  IdentProof.ident_refines program interface at_exact
theorem at_refines : AtRefines program := Callee.at_refines interface at_exact

def scanRow : Row := ⟨LaserFragment.fn_934,LaserFragment.fn_934,ScanPre,scanWritesFor,scanMutable⟩

inductive ScanCall where
  | «at» | vendor | ident | number | template | punct | emit

def scanCallees : ScanCall → Row
  | .at => atRow
  | .vendor => vendorRow
  | .ident => identRow V2.shapeIdent
  | .number => numberRow
  | .template => templateRow
  | .punct => punctRow
  | .emit => ⟨LaserFragment.fn_933,V2.shapeEmit,EmitPre,emitWrites,["s@989.ntok"]⟩

theorem vendor_head_supported : BodySupported LaserFragment.fn_949 := by
  apply bodySupported_of_no_return_buffers
  apply returnBuffers_empty_of_direct
  decide +kernel

theorem scan_head_supported : BodySupported LaserFragment.fn_934 := by
  apply bodySupported_of_no_return_buffers
  apply returnBuffers_empty_of_direct
  decide +kernel

/-- The residuals have no completed variant-run premise. Each call-site row
includes the exact callee admission, prepared EntryPair, resumed Sync and source
cut bound from Family.lean; unchanged helper refinements retain S3's predicates.
-/
structure ScanRows : Prop where
  vendorInternal : ∀ i : Invocation program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre,
    InternalReplay lexerS3 program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i)
  vendorSites : CallSites program vendorRow (Sync (fun _ _ _ => False) []) Bool
    (vendorCallees V2.shapeIdent) (fun _ => True)
  otherHelpers : OtherScanRows program
  internal : ∀ i : Invocation program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre,
    InternalReplay lexerS3 program i.av (Sync scanWritesFor scanMutable i) (LocalStop i)
  sites : CallSites program scanRow (Sync scanWritesFor scanMutable) ScanCall scanCallees (fun _ => True)

theorem scan_refines_of_rows (rows : ScanRows)
    (emit : EmitRefines program V2.shapeEmit) (ident : IdentRefines program V2.shapeIdent) :
    ScanRefines program LaserFragment.fn_934 := by
  have vendor : VendorRefines program := vendor_refines_of_rows program interface at_exact V2.shapeIdent
    ident (Sync (fun _ _ _ => False) [])
    (sync_body_rows (fun _ _ _ => False) [] vendor_head_supported rows.vendorInternal) rows.vendorSites
  apply unchanged_refines_of_sync program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable
    scan_frozen scan_head_supported rows.internal ScanCall scanCallees (fun _ => True) rows.sites
  intro key _
  cases key with
  | «at» => exact at_refines
  | vendor => exact vendor
  | ident => exact ident
  | number => exact rows.otherHelpers.number
  | template => exact rows.otherHelpers.template
  | punct => exact rows.otherHelpers.punct
  | emit => exact emit

/-- Both changed leaves are closed at this program; only ScanRows remains. -/
theorem scan_refines (rows : ScanRows) : ScanRefines program LaserFragment.fn_934 :=
  scan_refines_of_rows rows emit_refines ident_refines

inductive RootCall where
  | trimmed | «at» | declaration | scan | emit

def rootCallees : RootCall → Row
  | .trimmed => trimmedRow
  | .at => atRow
  | .declaration => declarationRow
  | .scan => scanRow
  | .emit => ⟨LaserFragment.fn_933,V2.shapeEmit,EmitPre,emitWrites,["s@989.ntok"]⟩

structure RootRows (R : RootRelated program LaserFragment.fn_935) : Prop where
  body : RootBodyRows program LaserFragment.fn_935 R
  sites : TerminalCallSites program (rootRow LaserFragment.fn_935) R RootCall rootCallees (fun _ => True)
  otherHelpers : OtherRootRows program

theorem lex_spans_refines_of_rows (R : RootRelated program LaserFragment.fn_935) (rows : RootRows R)
    (emit : EmitRefines program V2.shapeEmit) (scan : ScanRefines program LaserFragment.fn_934) :
    RootRefines program LaserFragment.fn_935 := by
  apply rootRefines_of_bodyRows_terminalCallSites program LaserFragment.fn_935 interface R rows.body
    RootCall rootCallees (fun _ => True) rows.sites
  intro key _
  cases key with
  | trimmed => exact rows.otherHelpers.trimmed
  | «at» => exact at_refines
  | declaration => exact rows.otherHelpers.declaration
  | scan => exact scan
  | emit => exact emit

theorem lex_spans_refines (R : RootRelated program LaserFragment.fn_935) (rows : RootRows R)
    (scan : ScanRefines program LaserFragment.fn_934) : RootRefines program LaserFragment.fn_935 :=
  lex_spans_refines_of_rows R rows emit_refines scan

theorem lite_rows (scanRows : ScanRows) (R : RootRelated program LaserFragment.fn_935)
    (rootRows : RootRows R) :
    ScanRefines program LaserFragment.fn_934 ∧ RootRefines program LaserFragment.fn_935 :=
  ⟨scan_refines scanRows,lex_spans_refines R rootRows (scan_refines scanRows)⟩

#print axioms emit_refines
#print axioms ident_refines
#print axioms scan_refines
#print axioms lex_spans_refines
#print axioms lite_rows
end S4Shape.Callee.Lite
