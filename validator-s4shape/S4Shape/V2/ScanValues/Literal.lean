import S4Shape.V2.ScanValues.Comment
import S4Shape.V2.ScanValues.LockstepScopeReturn
import S4Shape.V2.ScanValues.Scalar
import S4Shape.V2.ScanValues.Column
import S4Shape.V2.ScanValues.Commit
import S4Shape.V2.ScanValues.Depth
import S4Shape.V2.Scan.Progress

-- @ref LLP 0002.003#118-s4-the-route — assemble the scalar row over the three remaining literal token-route replays.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- Residuals start at the concrete synchronized body checkpoint. They retain
actual paths, exact scalar/return sites at failure, and a synchronized header
with strict cursor progress on success. Whitespace/comment are already proved. -/
structure TokenRows : Prop where
  identifier : EmitRefines → IdentRefines → Replay.Route ScanProgress.Identifier
  decimal : EmitRefines → Replay.Route ScanProgress.Decimal
  quoted : EmitRefines → Replay.Route ScanProgress.Quoted

def TokenRows.bodyRows (rows : TokenRows) : Replay.BodyRows where
  whitespace := White.whitespace
  comment := Comment.comment
  identifier := rows.identifier
  decimal := rows.decimal
  quoted := rows.quoted

theorem literal_scalar_rows (rows : TokenRows) (effects : ScanValueEffects)
    (emit : EmitRefines) (ident : IdentRefines) : ScanReturnValues ∧ ScanMutableValues :=
  Replay.scalar_rows_of_replay (Replay.exact_replay_of_routes rows.bodyRows emit ident)
    Lockstep.scoped_endpoints effects

theorem literal_return_values (rows : TokenRows) (effects : ScanValueEffects)
    (emit : EmitRefines) (ident : IdentRefines) : ScanReturnValues :=
  (literal_scalar_rows rows effects emit ident).1

theorem literal_mutable_values (rows : TokenRows) (effects : ScanValueEffects)
    (emit : EmitRefines) (ident : IdentRefines) : ScanMutableValues :=
  (literal_scalar_rows rows effects emit ident).2

/-- Exact replacement for SemanticRows.scanValues once the three token-route
rows close. The only independent premise is the memory lane's existing effects. -/
theorem scan_values_literal (rows : TokenRows)
    (effects : EmitRefines → IdentRefines → ScanValueEffects)
    (emit : EmitRefines) (ident : IdentRefines) :
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre := by
  obtain ⟨returned,mutable⟩ := literal_scalar_rows rows (effects emit ident) emit ident
  exact scan_values_of_rows returned mutable (effects emit ident)

/-- The exact same route witnesses also discharge scan progress. -/
theorem scan_progress_literal (rows : TokenRows) (emit : EmitRefines) (ident : IdentRefines) :
    Completes LaserFragment.fn_934 shapeScan ScanPre :=
  scan_progress_of_rows rows.bodyRows.progress emit ident

#print axioms literal_scalar_rows
#print axioms literal_return_values
#print axioms literal_mutable_values
#print axioms scan_values_literal
#print axioms scan_progress_literal
end S4Shape.V2.ScanValues
