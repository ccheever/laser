import S6.ScanLine.Callees
import Validator.Showcase.LexerCore.Rules.Control

-- @ref LLP 0002.003.001#8-the-s6-pilot — one control correspondence for every scan arm.
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 Hoare S6.Surface

inductive Flows : CoreRules.Symbolic.Flow → Surface.Flow → Prop where
  | normal : Flows .normal .normal
  | breakLoop : Flows .breakLoop .breakLoop
  | continueLoop : Flows .continueLoop .continueLoop
  | returned (values : Surface.returnValues result = .ok vs) :
      Flows (.returned vs) (.returned result)

end S6.ScanLine
