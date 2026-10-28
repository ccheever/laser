import SInline.ScanHeader
import S4Shape.V2.Scan.Rows

-- @ref LLP 0002.003#118-s4-the-route — wrap V2's body checkpoint with the actual inline continuation and cumulative effect.
namespace SInline.ScanBody
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress

 structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) where
   logical : S4Shape.V2.ScanProgress.BodyPoint o
   actual : Config
   projected : logical.variant = ScanRelation.shadow entry actual
     (.stmt S4Shape.V2.ScanProgress.body::S4Shape.V2.ScanProgress.marker o.finish logical.cursor (variantTail o))
   actualTodo : actual.todo = .stmt ScanCode.body::ScanCode.marker o.finish logical.cursor (ScanCode.tail entry)
   live : LiveFrame inlineScan actual
   effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable

 theorem reads (b : Point o entry) :
    Operational.Reads id b.logical.variant.frame b.logical.variant.state b.actual.frame b.actual.state := by
   rw [b.projected]
   exact ProjectionObservations.reads _ _ _ _ b.live.distinct

 theorem named_read (b : Point o entry) (name : Name)
    (declared : name ∈ S4Shape.V2.shapeScan.locals.map (·.name)) :
    b.logical.variant.frame.read b.logical.variant.state name = b.actual.frame.read b.actual.state name := by
   rw [b.projected]
   exact PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan b.actual entry.state scan_original_locals
     b.live.shape b.live.distinct name declared

 theorem lengths (b : Point o entry) (n : Name) :
    Hoare.Symbolic.Sound (eval b.logical.variant.frame b.logical.variant.state (.len n))
      (eval b.actual.frame b.actual.state (.len n)) := by
   rw [b.projected]
   exact .refl _

#print axioms reads
end SInline.ScanBody
