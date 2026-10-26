import S4Shape.Callee.RegionInstances

-- @ref LLP 0002.003#118-s4-the-route — one common replay assembly per unchanged V2-lite body, with only its source-provenance row left explicit.
namespace S4Shape.Callee.Round2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem punct_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_951 PunctPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_951 LaserFragment.fn_951 PunctPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface punct_supported punct_regions source

theorem punct_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_951 PunctPre (fun _ _ _ => False) []) :
    ∀ i : Invocation Lite.program LaserFragment.fn_951 LaserFragment.fn_951 PunctPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (punct_ordinary_rows source).internal

theorem number_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_938 NumberPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_938 LaserFragment.fn_938 NumberPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface number_supported number_regions source

theorem number_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_938 NumberPre (fun _ _ _ => False) []) :
    ∀ i : Invocation Lite.program LaserFragment.fn_938 LaserFragment.fn_938 NumberPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (number_ordinary_rows source).internal

theorem template_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_947 TemplatePre templateWrites []) :
    BodyRows Lite.program LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre
      templateWrites [] (Sync templateWrites []) :=
  body_rows_of_ordinary Lite.interface template_supported template_regions source

theorem template_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_947 TemplatePre templateWrites []) :
    ∀ i : Invocation Lite.program LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre,
      InternalReplay lexerS3 Lite.program i.av (Sync templateWrites [] i) (LocalStop i) :=
  (template_ordinary_rows source).internal

theorem trimmed_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_950 TrimmedPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface trimmed_supported trimmed_regions source

theorem trimmed_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_950 TrimmedPre (fun _ _ _ => False) []) :
    ∀ i : Invocation Lite.program LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (trimmed_ordinary_rows source).internal

theorem declaration_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_948 DeclarationPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface declaration_supported declaration_regions source

theorem declaration_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_948 DeclarationPre (fun _ _ _ => False) []) :
    ∀ i : Invocation Lite.program LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (declaration_ordinary_rows source).internal

theorem vendor_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []) :
    BodyRows Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  body_rows_of_ordinary Lite.interface vendor_supported vendor_regions source

theorem vendor_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []) :
    ∀ i : Invocation Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  (vendor_ordinary_rows source).internal

theorem scan_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable) :
    BodyRows Lite.program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre
      scanWritesFor scanMutable (Sync scanWritesFor scanMutable) :=
  body_rows_of_ordinary Lite.interface scan_supported scan_regions source

theorem scan_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_934 ScanPre scanWritesFor scanMutable) :
    ∀ i : Invocation Lite.program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre,
      InternalReplay lexerS3 Lite.program i.av (Sync scanWritesFor scanMutable i) (LocalStop i) :=
  (scan_ordinary_rows source).internal

theorem root_ordinary_rows
    (source : OrdinarySources Lite.program LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) []) :
    BodyRows Lite.program LaserFragment.fn_935 LaserFragment.fn_935 RootPre
      (fun a _ => rootWrites a) [] (Sync (fun a _ => rootWrites a) []) :=
  body_rows_of_ordinary Lite.interface root_supported root_regions source

theorem root_internal
    (source : OrdinarySources Lite.program LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) []) :
    ∀ i : Invocation Lite.program LaserFragment.fn_935 LaserFragment.fn_935 RootPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun a _ => rootWrites a) [] i) (LocalStop i) :=
  (root_ordinary_rows source).internal

#print axioms scan_internal
#print axioms root_internal
end S4Shape.Callee.Round2
