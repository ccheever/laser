import S4Shape.V2.Scan.Code

/-!
[observed] The scan spine, annotation and cursor declaration are direct
projections of the canonical literal. No generator equation is used.
-- @ref LLP 0002.003#118-s4-the-route — certify the concrete transformed scan without whole-function normalization.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def Spine (stmt : Stmt) : Prop :=
  ∃ init prep condition annotation body,
    stmt = .seq init (.seq (.while prep condition annotation body) ret)

theorem scan_spine : Spine shapeScan.body := ⟨_,_,_,_,_,rfl⟩

theorem body_shape : shapeScan.body = .seq initialization (.seq outer ret) := rfl

theorem outer_shape : outer = .while prep condition annotation body := rfl

theorem annotation_eq : annotation = expectedAnnotation := rfl

theorem cursor_decl : shapeScan.locals.find? (·.name == "i@1393") =
    some ⟨"i@1393", .int .w64 .unsigned .size, "i@1393"⟩ := rfl

#print axioms scan_spine
#print axioms body_shape
#print axioms outer_shape
#print axioms annotation_eq
#print axioms cursor_decl
end S4Shape.V2.ScanProgress
