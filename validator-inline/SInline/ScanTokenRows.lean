import SInline.ScanLoadedRows
import SInline.ScanCommit

-- @ref LLP 0002.003#118-s4-the-route — token arms need only reach a source candidate or matching local returns; common emit and backedge execution are already proved.
namespace SInline.ScanTokenRows
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

def Result (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b) : Prop :=
  (∃ f v, ScanRelation.PairedPath o r.logical.frozen r.actual f v ∧ ScanFinished.Finished o entry f v) ∨
  ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o r.logical.frozen r.actual c.logical.frozen c.actual

def Route (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : S4Shape.V2.ScanProgress.Origin) (entry : Config),
    o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry → LiveFrame inlineScan entry →
    ∀ (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b),
      select (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
        (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)) → Result o entry b r

structure Rows : Prop where
  identifier : Route S4Shape.V2.ScanProgress.Identifier
  decimal : Route S4Shape.V2.ScanProgress.Decimal
  quoted : Route S4Shape.V2.ScanProgress.Quoted

theorem loaded (row : Route select) : ScanLoadedRows.Route select := by
  intro o entry originFrame live b r selected
  rcases row o entry originFrame live b r selected with ⟨f,v,path,finish⟩ | ⟨c,path⟩
  · exact Or.inl ⟨f,v,path,finish⟩
  · obtain ⟨h,committed,_,larger⟩ := ScanCommit.replay o entry originFrame live b r c
    exact Or.inr ⟨h,path.trans committed,larger⟩

theorem rows (r : Rows) : ScanLoadedRows.Rows := ⟨loaded r.identifier,loaded r.decimal,loaded r.quoted⟩

#print axioms loaded
end SInline.ScanTokenRows

namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
/-- The three token-arm hypotheses are still required; this is not the M3 headline. -/
theorem recipe_refines_of_token_rows (rows : ScanTokenRows.Rows) :
    Refines lexerS3 inlineRecipeImage.toArtifact := recipe_refines_of_loaded_routes (ScanTokenRows.rows rows)
#print axioms recipe_refines_of_token_rows
end SInline
