import S4Shape.Callee.ClosedInternal

-- @ref LLP 0002.003#118-s4-the-route — one common replay assembly per unchanged V2-lite body, with source coverage and the local prefix bound discharged.
namespace S4Shape.Callee.Round2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem punct_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_951 LaserFragment.fn_951 PunctPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  Round3.punct_ordinary_rows Lite.interface

theorem punct_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_951 LaserFragment.fn_951 PunctPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  punct_ordinary_rows.internal

theorem number_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_938 LaserFragment.fn_938 NumberPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  Round3.number_ordinary_rows Lite.interface

theorem number_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_938 LaserFragment.fn_938 NumberPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  number_ordinary_rows.internal

theorem template_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre
      templateWrites [] (Sync templateWrites []) :=
  Round3.template_ordinary_rows Lite.interface

theorem template_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre,
      InternalReplay lexerS3 Lite.program i.av (Sync templateWrites [] i) (LocalStop i) :=
  template_ordinary_rows.internal

theorem trimmed_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  Round3.trimmed_ordinary_rows Lite.interface

theorem trimmed_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_950 LaserFragment.fn_950 TrimmedPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  trimmed_ordinary_rows.internal

theorem declaration_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  Round3.declaration_ordinary_rows Lite.interface

theorem declaration_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_948 LaserFragment.fn_948 DeclarationPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  declaration_ordinary_rows.internal

theorem vendor_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) :=
  Round3.vendor_ordinary_rows Lite.interface

theorem vendor_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_949 LaserFragment.fn_949 VendorPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun _ _ _ => False) [] i) (LocalStop i) :=
  vendor_ordinary_rows.internal

theorem scan_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre
      scanWritesFor scanMutable (Sync scanWritesFor scanMutable) :=
  Round3.scan_ordinary_rows Lite.interface

theorem scan_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_934 LaserFragment.fn_934 ScanPre,
      InternalReplay lexerS3 Lite.program i.av (Sync scanWritesFor scanMutable i) (LocalStop i) :=
  scan_ordinary_rows.internal

theorem root_ordinary_rows :
    BodyRows Lite.program LaserFragment.fn_935 LaserFragment.fn_935 RootPre
      (fun a _ => rootWrites a) [] (Sync (fun a _ => rootWrites a) []) :=
  Round3.root_ordinary_rows Lite.interface

theorem root_internal :
    ∀ i : Invocation Lite.program LaserFragment.fn_935 LaserFragment.fn_935 RootPre,
      InternalReplay lexerS3 Lite.program i.av (Sync (fun a _ => rootWrites a) [] i) (LocalStop i) :=
  root_ordinary_rows.internal

#print axioms scan_internal
#print axioms root_internal
end S4Shape.Callee.Round2
