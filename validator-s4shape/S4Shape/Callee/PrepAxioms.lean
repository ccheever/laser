import S4Shape.Callee.PrepEntry
import S4Shape.Callee.PrepSites
import S4Shape.Callee.PrepReadonly
import S4Shape.Callee.PrepRootSites
import S4Shape.Callee.PrepCallerTransport
import Lean

/-!
[observed] Lane-local audit of every new definition/theorem cone. This is not
added to the package default target; the shared canonical/S3 audits are intact.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — check the actual prepared-call proof cones for admissions and added axioms.
-/
namespace S4Shape.Callee.PrepAudit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

run_cmd do
  let modules := #[`S4Shape.Callee.PrepBudget,
    `S4Shape.Callee.PrepCallerBounds,
    `S4Shape.Callee.PrepCallerTransport,
    `S4Shape.Callee.PrepEffects,
    `S4Shape.Callee.PrepEntry,
    `S4Shape.Callee.PrepInput,
    `S4Shape.Callee.PrepObstruction,
    `S4Shape.Callee.PrepReadonly,
    `S4Shape.Callee.PrepResume,
    `S4Shape.Callee.PrepReturn,
    `S4Shape.Callee.PrepRootSites,
    `S4Shape.Callee.PrepRoots,
    `S4Shape.Callee.PrepScanObstruction,
    `S4Shape.Callee.PrepScope,
    `S4Shape.Callee.PrepSites,
    `S4Shape.Callee.PrepStorage]
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut definitions : Nat := 0
  let mut theorems : Nat := 0
  for (name,info) in env.constants.toList do
    let ours := match env.getModuleIdxFor? name with
      | some index => modules.contains env.header.moduleNames[index.toNat]!
      | none => false
    if ours then
      match info with
      | .axiomInfo _ => throwError "new prep axiom: {name}"
      | .thmInfo _ | .defnInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
        match info with
        | .thmInfo _ => theorems := theorems+1
        | _ => definitions := definitions+1
      | _ => pure ()
  logInfo m!"Prep audit: {modules.size} modules, {theorems} theorem cones and {definitions} definition cones; zero admissions and only the standard three axioms."

#print axioms preparedPair_of_entries
#print axioms sync_normalize_private_root
#print axioms root_scan_preparation_obstruction
#print axioms no_root_callSites_of_scan_mismatch
#print axioms at_preparation_caller_bound_obstruction
#print axioms call_bound_of_localStop
#print axioms frozen_return_of_localStop
#print axioms returnValues_related
#print axioms call_effect_of_storage
#print axioms resumeAligned_of_prepared_policy
#print axioms call_sites_of_family_of_prep_rows
#print axioms unchanged_refines_of_prep_rows
end S4Shape.Callee.PrepAudit
