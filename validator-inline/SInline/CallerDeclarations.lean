import SInline.ExtendLocals
import SInline.EmitSites

-- @ref LLP 0002.003#118-s4-the-route — original caller destinations retain their types when cloned homes are appended.
namespace SInline.CallerDeclarations
open Validator Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

 theorem root_types : ∀ decl ∈ S4Shape.V2.shapeRoot.locals,
    (inlineRoot.locals.find? (·.name == decl.name)).map (·.ty) = some decl.ty := by decide +kernel
 theorem scan_types : ∀ decl ∈ S4Shape.V2.shapeScan.locals,
    (inlineScan.locals.find? (·.name == decl.name)).map (·.ty) = some decl.ty := by decide +kernel

 theorem root : ExtendLocals.Declarations S4Shape.V2.shapeRoot.locals inlineRoot.locals :=
  Sites.declarations_of_types _ _ id root_types
 theorem scan : ExtendLocals.Declarations S4Shape.V2.shapeScan.locals inlineScan.locals :=
  Sites.declarations_of_types _ _ id scan_types

#print axioms root
#print axioms scan
end SInline.CallerDeclarations
