import S4Shape.Callee.LiteWireLeaves
import S4Shape.Callee.LiteWireRoot
import S4Shape.Callee.LiteWireRootFinish

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — wire the closed replay rows into the V2-lite floor, exposing only call sites.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def numberCallees (_ : Unit) : Row := thresholdRow

def templateCallees : Bool → Row
  | false => atRow
  | true => frameRow

/-- Each field is the direct output type of the generic prepared-site assembly.
The unchanged helpers still contain calls; their internal rows alone do not
discharge these two nested call-site obligations. -/
structure ScanCallSites : Prop where
  number : CallSites Lite.program numberRow (Sync (fun _ _ _ => False) [])
    Unit numberCallees (fun _ => True)
  template : CallSites Lite.program templateRow (Sync templateWrites [])
    Bool templateCallees (fun _ => True)
  scan : CallSites Lite.program Lite.scanRow (Sync scanWritesFor scanMutable)
    Lite.ScanCall Lite.scanCallees (fun _ => True)

def VendorCallSites : Prop :=
  CallSites Lite.program vendorRow (Sync (fun _ _ _ => False) [])
    Bool (vendorCallees V2.shapeIdent) (fun _ => True)

theorem other_scan_rows
    (number : CallSites Lite.program numberRow (Sync (fun _ _ _ => False) [])
      Unit numberCallees (fun _ => True))
    (template : CallSites Lite.program templateRow (Sync templateWrites [])
      Bool templateCallees (fun _ => True)) : OtherScanRows Lite.program := by
  refine ⟨punct_refines Lite.interface,?_,?_⟩
  · apply refines_of_bodyRows_callSites Lite.program numberRow (Sync (fun _ _ _ => False) [])
      number_frozen Round2.number_ordinary_rows Unit numberCallees (fun _ => True) number
    intro key _
    exact threshold_refines Lite.interface
  · apply refines_of_bodyRows_callSites Lite.program templateRow (Sync templateWrites [])
      template_frozen Round2.template_ordinary_rows Bool templateCallees (fun _ => True) template
    intro key _
    cases key with
    | false => exact Lite.at_refines
    | true => exact frame_refines Lite.interface

theorem scan_rows (vendor : VendorCallSites) (sites : ScanCallSites) : Lite.ScanRows :=
  ⟨Round2.vendor_internal,vendor,other_scan_rows sites.number sites.template,Round2.scan_internal,sites.scan⟩

theorem scan_refines (vendor : VendorCallSites) (sites : ScanCallSites) :
    ScanRefines Lite.program LaserFragment.fn_934 := Lite.scan_refines (scan_rows vendor sites)

def TerminalRootCallSites : Prop :=
  TerminalCallSites Lite.program (rootRow LaserFragment.fn_935) rootRelation
    Lite.RootCall Lite.rootCallees (fun _ => True)

theorem other_root_rows : OtherRootRows Lite.program :=
  ⟨trimmed_refines Lite.interface,declaration_refines Lite.interface⟩

theorem root_rows (sites : TerminalRootCallSites) : Lite.RootRows rootRelation :=
  ⟨root_body Lite.interface,sites,other_root_rows⟩

theorem lex_spans_refines_of_terminal_sites
    (vendor : VendorCallSites) (scan : ScanCallSites) (root : TerminalRootCallSites) :
    RootRefines Lite.program LaserFragment.fn_935 :=
  Lite.lex_spans_refines rootRelation (root_rows root) (scan_refines vendor scan)

/-- Exactly the existing root_call_sites_of_prep_rows output. -/
def RootCallSites : Prop :=
  CallSites Lite.program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
    Lite.RootCall Lite.rootCallees (fun _ => True)

theorem root_function_refines (vendor : VendorCallSites) (scan : ScanCallSites) (root : RootCallSites) :
    RootFunctionRefines Lite.program LaserFragment.fn_935 := by
  have helpers := other_root_rows
  apply refines_of_bodyRows_callSites Lite.program (rootRow LaserFragment.fn_935)
    (Sync (fun a _ => rootWrites a) []) root_frozen Round2.root_ordinary_rows
    Lite.RootCall Lite.rootCallees (fun _ => True) root
  intro key _
  cases key with
  | trimmed => exact helpers.trimmed
  | «at» => exact Lite.at_refines
  | declaration => exact helpers.declaration
  | scan => exact scan_refines vendor scan
  | emit => exact Lite.emit_refines

theorem lex_spans_refines (vendor : VendorCallSites) (scan : ScanCallSites) (root : RootCallSites) :
    RootRefines Lite.program LaserFragment.fn_935 :=
  root_refines_of_function (root_function_refines vendor scan root)

#print axioms other_scan_rows
#print axioms scan_rows
#print axioms root_rows
#print axioms lex_spans_refines
end S4Shape.Callee.LiteWire
