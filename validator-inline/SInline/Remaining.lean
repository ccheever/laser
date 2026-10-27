import SInline.ScanNondashPositive
import SInline.ScanPunctBody
import SInline.ScanTokenRows

-- @ref LLP 0002.003#118-s4-the-route — remove the closed ordinary identifier case from the remaining token-arm interface.
namespace SInline.Remaining
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

def OtherIdentifier : Prop :=
  ∀ (o : S4Shape.V2.ScanProgress.Origin) (entry : Config),
    o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry → LiveFrame inlineScan entry →
    ∀ (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b),
      S4Shape.V2.ScanProgress.Identifier (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
        (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)) →
      ¬ (letterByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = true ∨
        byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 95) → ScanTokenRows.Result o entry b r

theorem identifier (other : OtherIdentifier) : ScanTokenRows.Route S4Shape.V2.ScanProgress.Identifier := by
  intro o entry originFrame live b r selected
  by_cases positive : letterByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = true ∨
      byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 95
  · have slash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 47 := by
      intro eq
      simp [byteAt,eq,letterByte] at positive
    have dash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 45 := by
      intro eq
      simp [byteAt,eq,letterByte] at positive
    obtain ⟨initial,prefix_⟩ := ScanEntry.nonslash o entry originFrame live b r selected.1 slash
    obtain ⟨p,routed⟩ := ScanNondash.route o entry originFrame live b initial dash
    have flag : ScanSplit.IdentPunct.identifierFlag
        (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = true := by
      simpa [ScanSplit.IdentPunct.identifierFlag,byteAt,Bool.or_eq_true_iff] using positive
    obtain ⟨c,path⟩ := ScanNondashPositive.candidate o entry originFrame live b r p flag
    exact Or.inr ⟨c,prefix_.trans (routed.trans path)⟩
  · exact other o entry originFrame live b r selected positive

def EdgeIdentifier : Prop :=
  ∀ (o : S4Shape.V2.ScanProgress.Origin) (entry : Config),
    o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry → LiveFrame inlineScan entry →
    ∀ (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b),
      S4Shape.V2.ScanProgress.Identifier (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
        (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)) →
      ¬ (letterByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = true ∨
        byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 95) →
      (byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 47 ∨
        byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 45) → ScanTokenRows.Result o entry b r

theorem other_identifier (edges : EdgeIdentifier) : OtherIdentifier := by
  intro o entry originFrame live b r selected negative
  by_cases edge : byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 47 ∨
      byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 45
  · exact edges o entry originFrame live b r selected negative edge
  · have slash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 47 := by
      intro eq
      exact edge (Or.inl (by simp [byteAt,eq]))
    have dash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 45 := by
      intro eq
      exact edge (Or.inr (by simp [byteAt,eq]))
    have flag : ScanSplit.IdentPunct.identifierFlag
        (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = false := by
      cases h : ScanSplit.IdentPunct.identifierFlag
          (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor with
      | false => rfl
      | true => exact False.elim (negative (by
          simpa [ScanSplit.IdentPunct.identifierFlag,byteAt,Bool.or_eq_true_iff] using h))
    obtain ⟨e,prefix_⟩ := ScanEntry.nonslash o entry originFrame live b r selected.1 slash
    obtain ⟨p,routed⟩ := ScanNondash.route o entry originFrame live b e dash
    obtain ⟨q⟩ := ScanPunctEntry.enter o entry originFrame live b p selected flag
    rcases ScanPunctBody.execute o entry originFrame live b r p q with ⟨f,v,path,finished⟩ | ⟨c,path⟩
    · exact Or.inl ⟨f,v,prefix_.trans (routed.trans (q.path.trans path)),finished⟩
    · exact Or.inr ⟨c,prefix_.trans (routed.trans (q.path.trans path))⟩

structure Rows : Prop where
  identifierOther : EdgeIdentifier
  decimal : ScanTokenRows.Route S4Shape.V2.ScanProgress.Decimal
  quoted : ScanTokenRows.Route S4Shape.V2.ScanProgress.Quoted

theorem token_rows (r : Rows) : ScanTokenRows.Rows :=
  ⟨identifier (other_identifier r.identifierOther),r.decimal,r.quoted⟩

#print axioms identifier
#print axioms other_identifier
end SInline.Remaining

namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
/-- Explicit remaining token-arm hypotheses; no unconditional image headline is claimed. -/
theorem recipe_refines_of_remaining (rows : Remaining.Rows) :
    Refines lexerS3 inlineRecipeImage.toArtifact := recipe_refines_of_token_rows (Remaining.token_rows rows)
#print axioms recipe_refines_of_remaining
end SInline
