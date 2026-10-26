import S4Shape.V2.Scan.Loaded
import S4Shape.V2.Scan.Progress
import S4Shape.V2.Scan.DecimalExponent

/-!
[inferred] The remaining rows begin after the common load has actually run.
Whitespace and comments are closed by literal replay. The numeric loop and
mantissa/exponent certificates are available independently to the decimal row.
-- @ref LLP 0002.003#118-s4-the-route — exact smaller residuals, without admissions or completed-run entry premises.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

def LoadedResult (o : Origin) (b : BodyPoint o) (r : LoadedPoint o b) : Prop :=
  (∃ f v, Path lexerS3 o.af r.frozen f ∧ Path shapeProgram o.av r.variant v ∧
    Returned f ∧ Returned v) ∨
  ∃ h : Header o, Path lexerS3 o.af r.frozen h.frozen ∧
    Path shapeProgram o.av r.variant h.variant ∧ b.cursor < h.cursor

/-- The byte and lookahead still select the original body's route, while the
execution obligation starts strictly after its initialized source load. -/
def LoadedRoute (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : Origin) (b : BodyPoint o) (r : LoadedPoint o b),
    select (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) → LoadedResult o b r

structure TokenRows : Prop where
  identifier : EmitRefines → IdentRefines → LoadedRoute Identifier
  decimal : EmitRefines → LoadedRoute Decimal
  quoted : EmitRefines → LoadedRoute Quoted

theorem route_of_loaded (remaining : LoadedRoute select) : Route select := by
  intro o b selected
  obtain ⟨r,readF,readV⟩ := load_pair o b
  rcases remaining o b r selected with stopped | advanced
  · obtain ⟨f,v,pathF,pathV,returnF,returnV⟩ := stopped
    exact Or.inl ⟨f,v,readF.trans pathF,readV.trans pathV,returnF,returnV⟩
  · obtain ⟨h,pathF,pathV,larger⟩ := advanced
    exact Or.inr ⟨h,readF.trans pathF,readV.trans pathV,larger⟩

theorem body_rows_of_tokens (rows : TokenRows) : BodyRows where
  whitespace := whitespace_route
  comment := comment_route
  identifier := fun emit ident => route_of_loaded (rows.identifier emit ident)
  decimal := fun emit => route_of_loaded (rows.decimal emit)
  quoted := fun emit => route_of_loaded (rows.quoted emit)

end S4Shape.V2.ScanProgress
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- Smaller canonical-row assembly: two closed routes and three residuals
starting after the checked paired load, with c initialized and Sync restored. -/
theorem scan_progress_of_tokens (rows : ScanProgress.TokenRows) :
    EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre :=
  scan_progress_of_rows (ScanProgress.body_rows_of_tokens rows)

#print axioms scan_progress_of_tokens
end S4Shape.V2
