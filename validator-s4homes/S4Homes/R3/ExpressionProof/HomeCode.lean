import S4Homes.R3.ExpressionProof.Inputs
import S4Homes.R3.ExpressionProof.Literals

/-!
[observed] Wide home syntax and values are proved in R3/HomeTransport.lean.
-- @ref LLP 0002.003#118-s4-the-route — instantiate the expression leaves with full-width canonical reads.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Encode (Item Label)
set_option Elab.async false
open Showcase.FragmentV1 Recipe
abbrev homeCode := R3.readHomeCode

theorem homeCode_recipe (layout : FunctionFrame) (home : Home) (_ht : home.ty ≠ .lane128) :
    ActionCode (S4Homes.readHome nozeroWide layout home 0) (homeCode layout home) :=
  R3.readHome_recipe layout home

theorem homeCode_value (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : Arm64.State) (value : Value) (_ht : home.ty ≠ .lane128)
    (_ha : home.ty.accepts value = true) (hb : s.x 6 = a.frames)
    (hv : R3.HomeValue a layout home s value) :
    (Lower.execList (homeCode layout home) s).x 0 = valueBits value :=
  R3.readHome_value a layout home s value hb hv
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
