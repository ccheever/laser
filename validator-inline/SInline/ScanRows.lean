import SInline.ScanFinished
import SInline.ScanWhiteRoute

-- @ref LLP 0002.003#118-s4-the-route — isolate the three remaining inline token-path obligations from the closed joint scanner control.
namespace SInline.ScanRows
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.ScanProgress

def BodyResult (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) : Prop :=
  (∃ f v, ScanRelation.PairedPath o b.logical.frozen b.actual f v ∧ ScanFinished.Finished o entry f v) ∨
  ∃ h : ScanRelation.Header o entry,
    ScanRelation.PairedPath o b.logical.frozen b.actual h.logical.frozen h.actual ∧ b.logical.cursor < h.logical.cursor

def Route (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : S4Shape.V2.ScanProgress.Origin) (entry : Config),
    o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry →
    LiveFrame inlineScan entry →
    ∀ (b : ScanBody.Point o entry),
      select (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
        (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)) → BodyResult o entry b

structure Rows : Prop where
  identifier : Route S4Shape.V2.ScanProgress.Identifier
  decimal : Route S4Shape.V2.ScanProgress.Decimal
  quoted : Route S4Shape.V2.ScanProgress.Quoted

end SInline.ScanRows
