import S4Shape.Callee.Lite

-- @ref LLP 0002.003#118-s4-the-route — pin the actual prepared callee functions; V2-lite discharges every lookup unconditionally.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure PreparedLookups (q : Program) : Prop where
  atCall : q.function "at" = .ok LaserFragment.fn_944
  ident : q.function "ident_end" = .ok V2.shapeIdent
  vendor : q.function "vendor_end" = .ok LaserFragment.fn_949
  trimmed : q.function "trimmed_end" = .ok LaserFragment.fn_950
  declaration : q.function "declaration" = .ok LaserFragment.fn_948
  number : q.function "number_overflows" = .ok LaserFragment.fn_938
  template : q.function "template_end" = .ok LaserFragment.fn_947
  punct : q.function "punct" = .ok LaserFragment.fn_951
  emit : q.function "emit" = .ok V2.shapeEmit
  scan : q.function "scan_line" = .ok LaserFragment.fn_934

theorem lite_prepared_lookups : PreparedLookups Lite.program where
  atCall := Lite.at_exact
  ident := Lite.ident_exact
  vendor := Lite.vendor_exact
  trimmed := rfl
  declaration := rfl
  number := (Lite.unchanged_function "number_overflows" (by decide) (by decide)).symm
  template := (Lite.unchanged_function "template_end" (by decide) (by decide)).symm
  punct := (Lite.unchanged_function "punct" (by decide) (by decide)).symm
  emit := Lite.emit_exact
  scan := Lite.scan_exact

end S4Shape.Callee
