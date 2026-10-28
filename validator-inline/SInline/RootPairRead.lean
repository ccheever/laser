import SInline.RootRead

-- @ref LLP 0002.003#118-s4-the-route — expose the original joint named reads in the actual enlarged root frame.
namespace SInline.RootPairRead
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.RootMemory

theorem named (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d) (name : Name) (member : name ∈ Stages.readNames stage) :
    c.frame.read c.state name = d.frame.read d.state name :=
  (pair.reads name member).trans (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals live.shape name
    (RootProjection.stage_names stage name member))

#print axioms named
end SInline.RootPairRead
