import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — kernel check of the exact root return sites.
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def rootExitCheck : Bool := (Array.range 1251).all (fun index =>
  if Certificate.source index = .branchReg 30 true then decide (nexts index = []) else true)

theorem root_exits_checked : rootExitCheck = true := by decide +kernel


end STune.Split.Values
