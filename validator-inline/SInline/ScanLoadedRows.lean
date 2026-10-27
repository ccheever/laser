import SInline.ScanLoaded
import SInline.ScanReplay

-- @ref LLP 0002.003#118-s4-the-route — residual token routes begin after the proved initialized source load, with their real inline continuation.
namespace SInline.ScanLoadedRows
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.ScanProgress

def Result (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b) : Prop :=
  (∃ f v, ScanRelation.PairedPath o r.logical.frozen r.actual f v ∧ ScanFinished.Finished o entry f v) ∨
  ∃ h : ScanRelation.Header o entry,
    ScanRelation.PairedPath o r.logical.frozen r.actual h.logical.frozen h.actual ∧ b.logical.cursor < h.logical.cursor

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

theorem route (row : Route select) : ScanRows.Route select := by
  intro o entry originFrame live b selected
  obtain ⟨r,prefix_⟩ := ScanLoaded.load o entry originFrame live b
  rcases row o entry originFrame live b r selected with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,prefix_.trans path,finish⟩
  · exact Or.inr ⟨h,prefix_.trans path,larger⟩

theorem rows (r : Rows) : ScanRows.Rows := ⟨route r.identifier,route r.decimal,route r.quoted⟩

#print axioms route
end SInline.ScanLoadedRows

namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
theorem recipe_refines_of_loaded_routes (rows : ScanLoadedRows.Rows) :
    Refines lexerS3 inlineRecipeImage.toArtifact := recipe_refines_of_routes (ScanLoadedRows.rows rows)
#print axioms recipe_refines_of_loaded_routes
end SInline
