import Validator.S3
import Lean

/-!
[observed] Reproducible headline axiom reports and exact admission reachability.
[inferred] Only the four simulation and six root split lemmas listed below are
permitted to remain admitted during this integration handoff. Removing their
admissions needs no change here; any additional admission makes this audit fail.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — report the kernel's actual dependencies.
-/
#print axioms Validator.Showcase.FragmentV1.Lexer.helper_summaries
#print axioms Validator.S3.entry_start
#print axioms Validator.S3.source_completion
#print axioms Validator.S3.input_contract_of_regions
#print axioms Validator.S3.stateRel_with_memory
#print axioms Validator.S3.lexer_compiles_with
#print axioms Validator.S3.lexer_compatible
#print axioms Validator.S3.lexer_coverage
#print axioms Validator.S3.run_initialized
#print axioms Validator.S3.raw_data_safe
#print axioms Validator.S3.lexer_completion
#print axioms Validator.S3.lexer_encoded_refines
#print axioms Validator.S3.lexer_encoded_refines_at
#print axioms Validator.S3.lexer_arm64_run
#print axioms Validator.S3.lexer_abi

#print axioms Validator.Lower.FragmentV1.Simulation.entry_stateRel
#print axioms Validator.Lower.FragmentV1.Simulation.statement_steps
#print axioms Validator.Lower.FragmentV1.Simulation.frame_steps
#print axioms Validator.Lower.FragmentV1.Simulation.terminal_completion
#print axioms Validator.Showcase.FragmentV1.Lexer.RootSplit.snapshot_step
#print axioms Validator.Showcase.FragmentV1.Lexer.RootSplit.indentation_scan_step
#print axioms Validator.Showcase.FragmentV1.Lexer.RootSplit.refusal_recovery_step
#print axioms Validator.Showcase.FragmentV1.Lexer.RootSplit.structural_success_step
#print axioms Validator.Showcase.FragmentV1.Lexer.RootSplit.eof_step
#print axioms Validator.Showcase.FragmentV1.Lexer.RootSplit.checked_observation_step

namespace Validator.S3.Audit
open Lean Elab Command

private def knownSplits : Array Name := #[
  ``Lower.FragmentV1.Simulation.entry_stateRel,
  ``Lower.FragmentV1.Simulation.Statements.data_steps,
  ``Lower.FragmentV1.Simulation.Frames.call_entry,
  ``Lower.FragmentV1.Simulation.Frames.explicit_return,
  ``Lower.FragmentV1.Simulation.Frames.return_resume,
  ``Lower.FragmentV1.Simulation.terminal_completion,
  ``Showcase.FragmentV1.Lexer.RootSplit.snapshot_step,
  ``Showcase.FragmentV1.Lexer.RootSplit.indentation_scan_step,
  ``Showcase.FragmentV1.Lexer.RootSplit.refusal_recovery_step,
  ``Showcase.FragmentV1.Lexer.RootSplit.structural_success_step,
  ``Showcase.FragmentV1.Lexer.RootSplit.eof_step,
  ``Showcase.FragmentV1.Lexer.RootSplit.checked_observation_step]

/-- Prune the traversal using the kernel axiom report; inspect bodies only
along dependencies that actually reach the admission axiom. -/
private partial def admissions (name : Name) : StateRefT NameSet CommandElabM (Array Name) := do
  if name == ``sorryAx || (← get).contains name then return #[]
  modify (·.insert name)
  if !(← collectAxioms name).contains ``sorryAx then return #[]
  let info ← getConstInfo name
  let expressions := #[info.type] ++ (info.value? true).toArray
  let mut found := if expressions.any (·.hasSorry) then #[name] else #[]
  for expression in expressions do
    for dependency in expression.getUsedConstants do
      found := found ++ (← admissions dependency)
  return found

run_cmd do
  let headlines := #[
    ``Showcase.FragmentV1.Lexer.helper_summaries,
    ``S3.entry_start, ``S3.source_completion, ``S3.input_contract_of_regions,
    ``S3.stateRel_with_memory, ``S3.lexer_compiles_with, ``S3.lexer_compatible,
    ``S3.lexer_coverage, ``S3.run_initialized, ``S3.raw_data_safe,
    ``S3.lexer_completion, ``S3.lexer_encoded_refines, ``S3.lexer_encoded_refines_at,
    ``S3.lexer_arm64_run, ``S3.lexer_abi]
  let permitted := #[``propext, ``Classical.choice, ``Quot.sound, ``sorryAx]
  for headline in headlines do
    let axioms ← collectAxioms headline
    for axiomName in axioms do
      unless permitted.contains axiomName do
        throwError "{headline}: unexpected axiom {axiomName}"
    let reached ← (admissions headline).run' {}
    for split in reached do
      unless knownSplits.contains split do
        throwError "{headline}: unexpected admitted declaration {split}"
    logInfo m!"{headline}: {reached.size} admitted declarations: {reached.toList}"
  let modules := #[`Validator.S3, `Validator.S3.Source, `Validator.S3.Memory,
    `Validator.S3.Raw, `Validator.S3.Compilation, `Validator.S3.Axioms,
    `Validator.Showcase.LexerCore.Helpers]
  let env ← getEnv
  let mut checked : Nat := 0
  for (name, info) in env.constants.toList do
    if let some index := env.getModuleIdxFor? name then
      if modules.contains env.header.moduleNames[index.toNat]! then
        checked := checked+1
        if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
          throwError "owned declaration contains an admission: {name}"
        if let .axiomInfo _ := info then
          throwError "owned declaration adds an axiom: {name}"
  logInfo m!"Owned module audit: {checked} declarations, no direct admissions or added axioms"

end Validator.S3.Audit
