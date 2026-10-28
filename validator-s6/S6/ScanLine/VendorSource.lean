import S6.ScanLine.IdentifierSource
import Validator.Showcase.LexerCore.ScanIdentPunct.VendorAtoms

/-!
[observed] The vendor prelude binds the actual conditional result and then
introduces mutable kind. [inferred] One source prefix serves both choices.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual source vendor and kind bindings.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope}

def vendorKeep : List Name := Scan.scanKeep++extra
def vendorPrelude : List Surface.Stmt := (loopBody.drop 5).take 2

def vendorValue : Surface.Expr := .conditional (.binary .eq (.var "c") (.num .u8 45))
  (.call "vendor_end" [.var "b",.var "i",.var "end"]) (.var "i")

def vendorFinal (s : Scope) (value : Nat) : Scope :=
  bind (bind s "vendor" false (Val.nat .size value)) "kind" true (Val.nat .u32 0)

theorem vendor_prelude_shape : vendorPrelude =
    [.binding false "vendor" none vendorValue,.binding true "kind" (some (.int .u32)) (.num .u32 0)] := rfl

theorem vendor_source (value : ExprPath fullLayouts fullProgram vendorValue s (Val.nat .size result) s) :
    Prefix fullLayouts fullProgram vendorPrelude s .normal (vendorFinal s result) := by
  rw [vendor_prelude_shape]
  exact Prefix.binding value (Prefix.binding (ExprPath.num (by decide)) Prefix.nil)

theorem vendor_source_effect : LocalEffect ["vendor","kind"] s (vendorFinal s value) :=
  (LocalEffect.bind (by simp)).trans (LocalEffect.bind (by simp))

theorem vendor_source_view (view : SourceView a s) : SourceView a (vendorFinal s value) :=
  (view.bind (by decide)).bind (by decide)

theorem vendor_source_read (available : s.loans.contains "vendor" = false) :
    machineRead (vendorFinal s value).context (vendorFinal s value).loans "vendor" = .ok (Val.nat .size value) :=
  (read_bind_other (by decide)).trans (read_bind_scalar available)

theorem vendor_source_kind (available : s.loans.contains "kind" = false) :
    machineRead (vendorFinal s value).context (vendorFinal s value).loans "kind" = .ok (Val.nat .u32 0) :=
  read_bind_scalar available

theorem vendor_source_writable (available : s.loans.contains "kind" = false) :
    ((vendorFinal s value).readonly.contains "kind" || (vendorFinal s value).loans.contains "kind") = false := by
  have absent : "kind" ∉ s.loans := by simpa using available
  simp [vendorFinal,bind,absent]

theorem vendor_keep_scan : ∀ name ∈ Scan.scanReadonly, name ∈ vendorKeep :=
  fun _ member => List.mem_append_left _ (List.mem_append_left _ member)

#print axioms vendor_source
end S6.ScanLine
