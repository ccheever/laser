import S4Shape.Callee.Axioms
import S4Shape.Callee.InternalInstances
import S4Shape.Callee.BoundedSource
import S4Shape.Callee.DescriptorInstances
import S4Shape.Callee.ControlNext
import S4Shape.Callee.Obstructions

/-!
[observed] The Round-2 audit is retained for its conditional replay interfaces.
InternalInstances now imports Round 3's closed source proofs; no default target
or shared gate is changed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the full unchanged-body replay extension without admissions.
-/
namespace S4Shape.Callee.Round2Audit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut checked : Nat := 0
  for (name,info) in env.constants.toList do
    if (`S4Shape.Callee).isPrefixOf name || name.toString.startsWith "_private.S4Shape.Callee." then
      match info with
      | .axiomInfo _ => throwError "new callee axiom: {name}"
      | .thmInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
        checked := checked+1
      | _ => pure ()
  logInfo m!"Callee round 2 audit: {checked} theorem cones checked; zero admissions; includes the closed Round-3 instances."

#print axioms internal_replay_of_source
#print axioms internal_replay_of_bound_coverage
#print axioms unchanged_refines_of_ordinary
#print axioms sync_load_of_frozen_next
#print axioms sync_store_of_frozen_next
#print axioms sync_loadLane
#print axioms sync_storeLane
#print axioms sync_checkAccess
#print axioms sync_control_of_next
#print axioms root_localPrefixBound
#print axioms Round2.punct_internal
#print axioms Round2.number_internal
#print axioms Round2.template_internal
#print axioms Round2.trimmed_internal
#print axioms Round2.declaration_internal
#print axioms Round2.vendor_internal
#print axioms Round2.scan_internal
#print axioms Round2.root_internal
#print axioms skip_internal_obstruction
end S4Shape.Callee.Round2Audit
