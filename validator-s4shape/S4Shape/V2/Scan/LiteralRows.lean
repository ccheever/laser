import S4Shape.V2.Scan.DecimalRows

/-!
[inferred] Literal-round assembly. Two routes and the paired numeric interior
are closed; the exact remaining entry/tail and other token routes are explicit.
-- @ref LLP 0002.003#118-s4-the-route — preserve the canonical scanProgress type without adding admissions.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

structure LiteralRows : Prop where
  identifier : EmitRefines → IdentRefines → LoadedRoute Identifier
  decimalEntry : Decimal.EntryReplay
  decimalTail : EmitRefines → Decimal.TailReplay
  quoted : EmitRefines → LoadedRoute Quoted

theorem token_rows_of_literal_rows (rows : LiteralRows) : TokenRows where
  identifier := rows.identifier
  decimal := Decimal.decimal_loaded_of_rows ⟨rows.decimalEntry,rows.decimalTail⟩
  quoted := rows.quoted

end S4Shape.V2.ScanProgress
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- Exact scanProgress assembly over four smaller literal residuals. -/
theorem scan_progress_of_literal_rows (rows : ScanProgress.LiteralRows) :
    EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre :=
  scan_progress_of_tokens (ScanProgress.token_rows_of_literal_rows rows)

#print axioms scan_progress_of_literal_rows
end S4Shape.V2
