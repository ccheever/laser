import S4Shape.Callee.RootFrozen
import S4Shape.Callee.SourceRegionInstances

-- @ref LLP 0002.003#118-s4-the-route — close ordinary replay for all eight unchanged bodies, independently of the CallSites row.
namespace S4Shape.Callee.Round3
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program}

theorem root_source : OrdinarySources q LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] :=
  fun i => ordinarySource_of_bound_coverage (fun a _ => rootWrites a) [] i root_frozen
    (root_bound i) (root_bounded_source i)

theorem punct_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_951 LaserFragment.fn_951 PunctPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary interface Round2.punct_supported (punct_regions interface) punct_source

theorem punct_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_951 LaserFragment.fn_951 PunctPre,
      InternalReplay lexerS3 q i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (punct_ordinary_rows interface).internal

theorem number_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_938 LaserFragment.fn_938 NumberPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary interface Round2.number_supported (number_regions interface) number_source

theorem number_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_938 LaserFragment.fn_938 NumberPre,
      InternalReplay lexerS3 q i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (number_ordinary_rows interface).internal

theorem template_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre
      templateWrites [] (Sync templateWrites []) :=
  body_rows_of_ordinary interface Round2.template_supported (template_regions interface) template_source

theorem template_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre,
      InternalReplay lexerS3 q i.av (Sync templateWrites [] i) (LocalStop i) :=
  (template_ordinary_rows interface).internal

theorem trimmed_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary interface Round2.trimmed_supported (trimmed_regions interface) trimmed_source

theorem trimmed_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre,
      InternalReplay lexerS3 q i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (trimmed_ordinary_rows interface).internal

theorem declaration_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary interface Round2.declaration_supported (declaration_regions interface) declaration_source

theorem declaration_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre,
      InternalReplay lexerS3 q i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (declaration_ordinary_rows interface).internal

theorem vendor_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary interface Round2.vendor_supported (vendor_regions interface) vendor_source

theorem vendor_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre,
      InternalReplay lexerS3 q i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (vendor_ordinary_rows interface).internal

theorem scan_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre
      scanWritesFor scanMutable (Sync scanWritesFor scanMutable) :=
  body_rows_of_ordinary interface Round2.scan_supported (scan_regions interface) scan_source

theorem scan_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre,
      InternalReplay lexerS3 q i.av (Sync scanWritesFor scanMutable i) (LocalStop i) :=
  (scan_ordinary_rows interface).internal

theorem root_ordinary_rows (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_935 LaserFragment.fn_935 RootPre
      (fun a _ => rootWrites a) [] (Sync (fun a _ => rootWrites a) []) :=
  body_rows_of_ordinary interface Round2.root_supported (root_regions interface) root_source

theorem root_internal (interface : SameInterface q) :
    ∀ i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre,
      InternalReplay lexerS3 q i.av (Sync (fun a _ => rootWrites a) [] i) (LocalStop i) :=
  (root_ordinary_rows interface).internal

theorem vendor_body_v2 :
    BodyRows V2.shapeProgram vendorRow.frozen vendorRow.variant vendorRow.pre
      vendorRow.writes vendorRow.mutable (Sync (fun _ _ _ => False) []) :=
  vendor_ordinary_rows ⟨V2.layouts_eq,V2.constants_eq,V2.entry_eq⟩

theorem vendor_refines_v2_of_callSites
    (sites : CallSites V2.shapeProgram vendorRow (Sync (fun _ _ _ => False) [])
      Bool (vendorCallees V2.shapeIdent) (fun _ => True)) : VendorRefines V2.shapeProgram :=
  vendor_refines_v2_of_rows V2.ident_refines _ vendor_body_v2 sites

#print axioms vendor_internal
#print axioms scan_internal
#print axioms root_internal
#print axioms vendor_refines_v2_of_callSites
end S4Shape.Callee.Round3
