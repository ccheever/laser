import S6.ScanLine.EndpointCall
import S6.ScanLine.ScalarIR
import S6.ScanLine.AllocIR

/-!
[inferred] Identifier routing has one generic conditional-expression proof and
two local assignments, shared by vendor and ordinary identifiers.
-- @ref LLP 0002.003.001#8-the-s6-pilot — selected identifier arm source composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {s : Scope}

def identifierKeep : List Name := Scan.scanReadonly ++ extra

theorem identifier_keep_prefix : ∀ n ∈ identifierKeep, n ∈ Scan.scanKeep++extra := by
  intro n member
  rcases List.mem_append.mp member with scalar | other
  · exact List.mem_append_left _ (List.mem_append_left _ scalar)
  · exact List.mem_append_right _ other

theorem identifier_keep_assign : ∀ n ∈ identifierKeep, n ∈ postRO++["s@1319.depth"] := by
  intro n member
  rcases List.mem_append.mp member with scalar | other
  · by_cases same : n = "s@1319.depth"
    · exact List.mem_append_right _ (by simp [same])
    · exact List.mem_append_left _ (List.mem_append_left _ (List.mem_filter.mpr ⟨scalar,by simpa using same⟩))
  · exact List.mem_append_left _ (List.mem_append_right _ other)

theorem identifier_keep_scan : ∀ n ∈ Scan.scanReadonly, n ∈ identifierKeep :=
  fun _ member => List.mem_append_left _ member

def identifierValue : Surface.Expr := .conditional (.binary .gt (.var "vendor") (.var "i"))
  (.var "vendor") (.call "ident_end" [.var "b",.var "i",.var "end"])

def identifierFinal (s : Scope) (next : Nat) : Scope := put (put s "i" (Val.nat .size next)) "kind" (Val.nat .u32 1)

theorem identifier_source (header : CursorScope a s cursor finish)
    (value : ExprPath fullLayouts fullProgram identifierValue s (Val.nat .size next) s) :
    Prefix fullLayouts fullProgram identifier s .normal (identifierFinal s next) := by
  rw [identifier_shape]
  apply Prefix.setLocal header.writeCursor value
  exact Prefix.setLocal header.caller.kind (ExprPath.num (by decide)) Prefix.nil

theorem identifier_source_header (header : CursorScope a s cursor finish) :
    CursorScope a (identifierFinal s next) next finish :=
  (header.put_cursor next).put_aux (by decide) (by decide) (by decide)

theorem identifier_source_effect : LocalEffect ["i","kind"] s (identifierFinal s next) :=
  (LocalEffect.put (by simp)).trans (LocalEffect.put (by simp))

theorem identifier_gt (header : CursorScope a s cursor finish)
    (vendorRead : machineRead s.context s.loans "vendor" = .ok (Val.nat .size vendor))
    (cursorBound : cursor < 2^64) (vendorBound : vendor < 2^64) :
    ExprPath fullLayouts fullProgram (.binary .gt (.var "vendor") (.var "i")) s (.bool (vendor > cursor)) s :=
  ExprPath.nat_binary (ExprPath.var vendorRead) (ExprPath.var header.cursor) rfl rfl vendorBound cursorBound (by
    simp [checkedBinary,Val.nat,IntTy.signed,IntTy.width,Value.asNat,Width.bits,
      BitVec.toNat_ofNat,Nat.mod_eq_of_lt vendorBound,Nat.mod_eq_of_lt cursorBound,lift,Except.mapError,
      show (IntTy.size != IntTy.size) = false from rfl,
      Bind.bind,Except.bind,Pure.pure,Except.pure])

#print axioms identifier_source
end S6.ScanLine
