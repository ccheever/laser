import S4Shape.V2.RootJoint.PreparedCalls
import S4Shape.V2.RootJoint.VariantPathContract

-- @ref LLP 0002.003#118-s4-the-route — share actual root-call execution contracts below their producers and consumers to avoid import cycles.
namespace S4Shape.V2.RootJoint.DirectCalls
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare RootSplit

def Resumed (a : EntryInput) (c d : Config) (post : Config → Config → Prop)
    (restF restV : List Task) : Prop := ∃ t u,
  Path a c t ∧ VariantPath a shapeRoot (rootWrites a) [] d u ∧ post t u ∧ t.todo = restF ∧ u.todo = restV

end S4Shape.V2.RootJoint.DirectCalls
