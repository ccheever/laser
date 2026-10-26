import S4Shape.Attempt
import Validator.S3
import Lean

/-!
[observed] Session handoff audit, not a new repository gate. S3 remains unchanged.
-- @ref LLP 0002.003#118-s4-the-route — name every admitted row and audit the actually closed proof cones.
-/
namespace S4Shape.Audit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

/-- Match collectAxioms' kernel-environment traversal, including opaque bodies
and inductive constructors. Quotient primitives have no dependencies there. -/
private def expressions (info : ConstantInfo) : Array Expr :=
  match info with
  | .quotInfo _ => #[]
  | _ => #[info.type] ++ (info.value? true).toArray

private def dependencies (info : ConstantInfo) : Array Name :=
  let names := (expressions info).foldl (fun names e => names ++ e.getUsedConstants) #[]
  match info with
  | .inductInfo value => names ++ value.ctors.toArray
  | _ => names

private def checkedInfo (name : Name) : CommandElabM ConstantInfo := do
  let some info := (← getEnv).checked.get.find? name
    | throwError "audit cannot inspect kernel declaration {name}"
  return info

/-- Prune the traversal using the kernel axiom report; inspect bodies only
along dependencies that actually reach the admission axiom. -/
private partial def admissions (name : Name) : StateRefT NameSet CommandElabM (Array Name) := do
  if name == ``sorryAx || (← get).contains name then return #[]
  modify (·.insert name)
  if !(← collectAxioms name).contains ``sorryAx then return #[]
  let info ← checkedInfo name
  let mut found := if (expressions info).any (·.hasSorry) then #[name] else #[]
  for dependency in dependencies info do
    found := found ++ (← admissions dependency)
  return found

private def reachedAdmissions (name : Name) : CommandElabM (Array Name) := do
  let reached ← (admissions name).run' {}
  if (← collectAxioms name).contains ``sorryAx && reached.isEmpty then
    throwError "{name}: reachable sorryAx cannot be attributed to a named declaration"
  return reached

private def checkExactAdmissions (expected actual : Array Name) : CommandElabM Unit := do
  unless expected.qsort Name.lt == actual.qsort Name.lt do
    throwError "admission mismatch: expected {expected.toList}, reached {actual.toList}; update expectedOpen only after reviewing the change"


run_cmd do
  let expected : Array Name := #[``S4Shape.scan_progress, ``S4Shape.scan_values, ``S4Shape.scan_memory,
    ``S4Shape.root_progress, ``S4Shape.root_values, ``S4Shape.root_memory,
    ``S4Shape.entry_transport, ``S4Shape.shape_programContract, ``S4Shape.shape_compiles,
    ``S4Shape.shape_certificate, ``S4Shape.shape_ingress, ``S4Shape.shape_coverage]
  let actual ← reachedAdmissions ``S4Shape.lexer_shape_refines_via
  checkExactAdmissions expected actual
  let standard := #[``propext, ``Classical.choice, ``Quot.sound]
  let closed := #[``S4Shape.port_eq_export, ``S4Shape.emit_refines,
    ``S4Shape.ident_refines, ``S4Shape.variant_ident_exact,
    ``S4Shape.substitution_and_composition, ``S4Shape.lowering_assembly,
    ``S4Shape.frozen_assembly, ``S4Shape.RefinesVia.frozen_witness,
    ``S4Shape.requested_headline_impossible, ``S4Shape.compiled_not_refines_frozen,
    ``S4Shape.function_assembly, ``S4Shape.root_function_assembly,
    ``S4Shape.caller_cells_equal, ``S4Shape.IdentProof.tables_exact,
    ``S4Shape.IdentProof.class_lookup, ``S4Shape.IdentProof.letter_lookup,
    ``S4Shape.IdentProof.table_admit_eq, ``S4Shape.IdentProof.first_stop_unique,
    ``S4Shape.IdentProof.first_stop_exists, ``S4Shape.IdentProof.loaded_class_test,
    ``S4Shape.IdentProof.loaded_letter_test, ``S4Shape.IdentProof.Frozen.frozen_loop_exact,
    ``S4Shape.IdentProof.Frozen.frozen_ident_exact, ``S4Shape.IdentProof.variant_at,
    ``S4Shape.IdentProof.ident_body, ``S4Shape.IdentProof.ident_locals,
    ``S4Shape.IdentProof.at_prepare_next, ``S4Shape.IdentProof.call_at_next,
    ``S4Shape.IdentProof.shape_fetch_sound, ``S4Shape.IdentProof.table_body_exec,
    ``S4Shape.IdentProof.table_invariants, ``S4Shape.IdentProof.table_rank,
    ``S4Shape.IdentProof.table_loop_exact, ``S4Shape.IdentProof.table_function_run,
    ``S4Shape.IdentProof.entry_context, ``S4Shape.IdentProof.admit_of_entry,
    ``Validator.S3.lexer_encoded_refines, ``Validator.S3.lexer_arm64_run, ``Validator.S3.lexer_abi]
  for name in closed do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "closed proof {name} has nonstandard axioms {axioms.toList}"
  logInfo m!"S4 shape audit: {closed.size} closed proof cones, {actual.size} exact named open rows; S3 unchanged."

#print axioms S4Shape.emit_refines
#print axioms S4Shape.ident_refines
#print axioms S4Shape.variant_ident_exact
#print axioms S4Shape.substitution_and_composition
#print axioms S4Shape.IdentProof.Frozen.frozen_ident_exact
#print axioms S4Shape.IdentProof.variant_at
#print axioms S4Shape.requested_headline_impossible
#print axioms S4Shape.lexer_shape_refines_via
#print axioms Validator.S3.lexer_encoded_refines
end S4Shape.Audit
