import CheckCost.Contract.Final
import ZContract
import Lean
open Lean Meta
set_option maxRecDepth 10000
set_option maxHeartbeats 400000
-- [observed] Compare stored expressions structurally, including referenced constant names.
run_meta do
  let constants := (← getEnv).constants
  unless (constants.find! `LaserFragment.program_contract).type ==
      (constants.find! `CheckCost.Contract.program_contract).type do
    throwError "statement differs: program_contract"
  logInfo "exact statement expression matches: 1"
#print axioms CheckCost.Contract.program_contract
