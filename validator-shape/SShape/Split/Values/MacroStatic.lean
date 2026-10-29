import SShape.Split.Values.MacroInfo
import SShape.Split.Values.Pure
import SShape.Split.Values.SmallPins
import SClean.RegisterPath

-- @ref LLP 0002.003#34-producers — check only the live interface, preserving x17 as an unconstrained scratch register.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def targetCode (number : Nat) : List Instr := Certificate.emitted (macroStart number)

def macroStatic (number band : Nat) : Bool :=
  sourceCheck number band &&
  decide ((plan number band).isEmpty = false) &&
  (instructions (plan number band)).all PureCases.eligible &&
  (instructions (plan number band)).all (SClean.RegisterPath.keeps 30) &&
  (targetCode number).all PureCases.eligible &&
  (targetCode number).all shapeReserved &&
  (targetCode number).all (SClean.RegisterPath.keeps 30) &&
  (targetCode number).all STune.Checker.internal &&
  decide (Certificate.point (macroStart number)+(targetCode number).length = Certificate.point (macroStop number)) &&
  decide ((plan number band).flatMap (fun item => Certificate.emitted item.1) = targetCode number) &&
  decide ((macroSrc number).val ∈ ordinaryLive (macroStart number)) &&
  (ordinaryLive (macroStop number)).all (fun q => decide (q < 31) &&
    (if q = (macroDst number).val then true else
      decide (q ∈ ordinaryLive (macroStart number)) &&
        (instructions (plan number band)).all (SClean.RegisterPath.keeps q) &&
        (targetCode number).all (SClean.RegisterPath.keeps q))) &&
  decide (boundary (macroStop number) = true ∧ macroStop number < 4419)

end SShape.Split.Values
