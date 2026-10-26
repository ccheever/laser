import S4Shape.V2.Prep.VendorSource
import S4Shape.Callee.Lite
import S4Shape.Callee.InternalInstances

-- @ref LLP 0002.003#118-s4-the-route — vendor refinement now needs only the concurrently owned ordinary replay row, with all nested call sites discharged.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

 theorem lite_vendor_prepared_rows :
    PreparedSiteRows Lite.program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []
      Bool (vendorCallees V2.shapeIdent) (fun _ => True) :=
  vendor_prepared_rows Lite.interface Lite.at_exact Lite.ident_exact

 theorem lite_vendor_call_sites :
    CallSites Lite.program vendorRow (Sync (fun _ _ _ => False) []) Bool
      (vendorCallees V2.shapeIdent) (fun _ => True) :=
  vendor_call_sites Lite.interface Lite.at_exact Lite.ident_exact

 theorem vendor_refines_of_internal
    (interface : SameInterface q) (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (identLookup : q.function "ident_end" = .ok V2.shapeIdent)
    (ident : IdentRefines q V2.shapeIdent)
    (internal : ∀ i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre,
      InternalReplay lexerS3 q i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i)) : VendorRefines q :=
  vendor_refines_of_rows q interface atLookup V2.shapeIdent ident (Sync (fun _ _ _ => False) [])
    (sync_body_rows (fun _ _ _ => False) [] Lite.vendor_head_supported internal)
    (vendor_call_sites interface atLookup identLookup)

 theorem lite_vendor_refines_of_internal
    (internal : ∀ i : Invocation Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i)) :
    VendorRefines Lite.program :=
  vendor_refines_of_internal Lite.interface Lite.at_exact Lite.ident_exact Lite.ident_refines internal

 theorem lite_vendor_refines_of_ordinary_source
    (source : OrdinarySources Lite.program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []) :
    VendorRefines Lite.program :=
  lite_vendor_refines_of_internal (Round2.vendor_internal source)

#print axioms vendor_refines_of_internal
#print axioms lite_vendor_refines_of_internal
#print axioms lite_vendor_refines_of_ordinary_source
#print axioms lite_vendor_prepared_rows
#print axioms lite_vendor_call_sites
end S4Shape.Callee
