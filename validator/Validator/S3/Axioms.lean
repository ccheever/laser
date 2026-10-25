import Validator.S3
import Validator.Lower.FragmentV1Alloc.Literal
import Validator.Lower.FragmentV1Alloc.MetadataLiteral
import Lean

/-!
[observed] Reproducible headline axiom reports and exact admission reachability.
[inferred] The reachable admissions must equal expectedOpen exactly. Closing a
listed lemma or introducing an admission requires an explicit audit-list change.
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
set_option maxRecDepth 16384
set_option maxHeartbeats 0
set_option Elab.async false

private def expectedOpen : Array Name := #[
  ``Lower.FragmentV1.Simulation.Statements.data_steps,
  ``Lower.FragmentV1.Simulation.Frames.call_entry,
  ``Lower.FragmentV1.Simulation.Frames.return_resume,
  ``Showcase.FragmentV1.Lexer.RootSplit.indentation_scan_step]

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

/-- Unlike admission search this walks the full closure: executable overrides
can be present in otherwise axiom-free definitions. -/
private partial def reachable (name : Name) : StateRefT NameSet CommandElabM Unit := do
  if (← get).contains name then return
  modify (·.insert name)
  for dependency in dependencies (← checkedInfo name) do
    reachable dependency

private def projectDeclaration (env : Environment) (name : Name) : Bool :=
  name.getRoot == `LaserFragment ||
    match env.getModuleIdxFor? name with
    | some index => env.header.moduleNames[index.toNat]!.getRoot == `Validator
    | none => name.getRoot == `Validator

private def rejectOverrides (names : NameSet) : CommandElabM Unit := do
  let env ← getEnv
  let mut violations : Array MessageData := #[]
  for name in names.toArray.qsort Name.lt do
    if projectDeclaration env name then
      if let some implementation := Compiler.getImplementedBy? env name then
        violations := violations.push m!"{name}: implemented_by {implementation}"
      if isExtern env name then
        violations := violations.push m!"{name}: extern override"
  unless violations.isEmpty do
    throwError "reachable project implementation overrides: {MessageData.joinSep violations.toList m!"; "}"
  logInfo m!"Implementation audit: {names.size} reachable declarations, no project overrides"

private def literalPins : CommandElabM (Array (Name × Expr)) := do
  let pins : Array (Name × TSyntax `term) := #[
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_words_literal,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.words)),
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_wordCount,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.words.length)),
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_entryOffset_literal,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.entryOffset)),
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_codeWords_literal,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.codeWords)),
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_codeBitmap_literal,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.codeBitmap)),
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_poolOffsets_literal,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.poolOffsets)),
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_frameBytes_literal,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.frameBytes)),
    (``_root_.Validator.Lower.FragmentV1Alloc.lexerImage_frameAlign_literal,
      ← `(_root_.Validator.Lower.FragmentV1Alloc.lexerImage.frameAlign))]
  pins.mapM fun (name, term) => do
    let expected ← liftTermElabM do
      instantiateMVars (← Term.elabTerm term none)
    return (name, expected)

private def checkLiteralPin (name : Name) (expected : Expr) : CommandElabM Unit := do
  let type := (← checkedInfo name).type
  -- Syntactic identity deliberately does not unfold a decoy image or an alias.
  unless type.isAppOfArity ``Eq 3 && type.getAppArgs[1]! == expected do
    throwError "{name}: literal theorem is not about the canonical lexerImage projection"

private def expectRejection (label : String) (action : CommandElabM Unit) : CommandElabM Unit := do
  let rejected ← try action; pure false catch _ => pure true
  unless rejected do throwError "audit regression accepted {label}"

-- The constructor admission exists only in this restored environment. No
-- admission-bearing test declaration is exported or imported by the build.
run_cmd withoutModifyingEnv do
  let datatype := `Validator.S3.Audit.ConstructorProbe
  let identity := `Validator.S3.Audit.constructorProbeIdentity
  liftTermElabM do
    withOptions (fun options => options.setBool `warn.sorry false) do
      let witness := mkApp2 (mkConst ``sorryAx [.succ .zero]) (mkConst ``Nat) (mkConst ``Bool.true)
      let premise := mkApp3 (mkConst ``Eq [.succ .zero]) (mkConst ``Nat) witness (mkNatLit 0)
      let constructor : Constructor := {
        name := datatype ++ `mk
        type := mkForall `h .default premise (mkConst datatype) }
      let inductiveType : InductiveType := {
        name := datatype
        type := mkSort .zero
        ctors := [constructor] }
      addDecl (.inductDecl [] 0 [inductiveType] false)
      addDecl (.thmDecl {
        name := identity
        levelParams := []
        type := mkForall `x .default (mkConst datatype) (mkConst datatype)
        value := mkLambda `x .default (mkConst datatype) (mkBVar 0) })
  unless (← collectAxioms identity).contains ``sorryAx do
    throwError "constructor regression failed to reproduce the axiom dependency"
  let reached ← reachedAdmissions identity
  unless reached == #[datatype ++ `mk] do
    throwError "constructor regression missed its named admission: {reached.toList}"
  expectRejection "unlisted constructor admission" (checkExactAdmissions #[] reached)
  expectRejection "closed expected admission" (checkExactAdmissions reached #[])
  expectRejection "unattributed admission axiom" do
    discard <| reachedAdmissions ``sorryAx
  logInfo "Audit regressions: constructor attribution, unattributed admission rejection, and both admission-set directions passed"

run_cmd withoutModifyingEnv do
  let logical := `Validator.S3.Audit.overrideProbe
  let implementation := `Validator.S3.Audit.overrideImplementation
  let external := `Validator.S3.Audit.externProbe
  liftTermElabM do
    for (name, value) in #[(logical, ``Bool.false), (implementation, ``Bool.true),
        (external, ``Bool.false)] do
      addDecl (.defnDecl {
        name := name
        levelParams := []
        type := mkConst ``Bool
        value := mkConst value
        hints := .abbrev
        safety := .safe })
  setImplementedBy logical implementation
  let .ok env := externAttr.setParam (← getEnv) external
      { entries := [.standard `all "laser_audit_extern_probe"] }
    | throwError "could not construct extern regression"
  setEnv env
  for name in #[logical, external] do
    let closure := (← (reachable name).run {}).2
    expectRejection s!"implementation override {name}" (rejectOverrides closure)
  let (_, expected) := (← literalPins)[0]!
  let alias := `Validator.S3.Audit.imageAlias
  let decoy := `Validator.S3.Audit.decoyLiteral
  liftTermElabM do
    addDecl (.defnDecl {
      name := alias
      levelParams := []
      type := (← getConstInfo ``Lower.FragmentV1Alloc.lexerImage).type
      value := mkConst ``Lower.FragmentV1Alloc.lexerImage
      hints := .abbrev
      safety := .safe })
    let lhs := expected.replace fun e =>
      if e.isConstOf ``Lower.FragmentV1Alloc.lexerImage then some (mkConst alias) else none
    addDecl (.thmDecl {
      name := decoy
      levelParams := []
      type := ← Meta.mkEq lhs lhs
      value := ← Meta.mkEqRefl lhs })
  expectRejection "definitionally equal image alias" (checkLiteralPin decoy expected)
  logInfo "Audit regressions: implemented_by, extern, and literal constant identity passed"

/-- Conservative source ban, including mentions in comments. Build and receipt
execution both run it, so an unrelated source file cannot hide a kernel bypass. -/
partial def checkKernelSources (directory : System.FilePath) : IO Nat := do
  let mut checked := 0
  for entry in ← directory.readDir do
    if (← entry.path.isDir) then
      checked := checked + (← checkKernelSources entry.path)
    else if entry.fileName.endsWith ".lean" then
      let text ← IO.FS.readFile entry.path
      let option := String.intercalate "." ["debug", "skipKernelTC"]
      let normalized := text.replace "«" "" |>.replace "»" ""
      if (normalized.splitOn option).length > 1 then
        throw (IO.userError s!"kernel-check bypass option in {entry.path}")
      checked := checked + 1
  return checked

run_cmd do
  let headlines := #[
    ``Showcase.FragmentV1.Lexer.helper_summaries,
    ``S3.entry_start, ``S3.source_completion, ``S3.input_contract_of_regions,
    ``S3.stateRel_with_memory, ``S3.lexer_compiles_with, ``S3.lexer_compatible,
    ``S3.lexer_coverage, ``S3.run_initialized, ``S3.raw_data_safe,
    ``S3.lexer_completion, ``S3.lexer_encoded_refines, ``S3.lexer_encoded_refines_at,
    ``S3.lexer_arm64_run, ``S3.lexer_abi]
  let literals ← literalPins
  for (name, expected) in literals do
    checkLiteralPin name expected
  logInfo m!"Literal identity audit: {literals.size} canonical lexerImage theorems"
  let standard := #[``propext, ``Classical.choice, ``Quot.sound]
  let mut actualOpen : NameSet := {}
  let mut closure : NameSet := {}
  for headline in headlines ++ literals.map Prod.fst do
    let permitted := standard ++
      (if expectedOpen.isEmpty || (literals.map Prod.fst).contains headline then #[] else #[``sorryAx])
    let axioms ← collectAxioms headline
    for axiomName in axioms do
      unless permitted.contains axiomName do
        throwError "{headline}: unexpected axiom {axiomName}"
    let reached ← reachedAdmissions headline
    for split in reached do
      unless expectedOpen.contains split do
        throwError "{headline}: unexpected admitted declaration {split}"
      actualOpen := actualOpen.insert split
    logInfo m!"{headline}: {reached.size} admitted declarations: {reached.toList}"
    closure := (← (reachable headline).run closure).2
  checkExactAdmissions expectedOpen actualOpen.toArray
  logInfo m!"Exact admission audit: {actualOpen.size} declarations match expectedOpen"
  rejectOverrides closure
  let modules := #[`Validator.S3, `Validator.S3.Source, `Validator.S3.Memory,
    `Validator.S3.Raw, `Validator.S3.Compilation, `Validator.S3.Axioms,
    `Validator.Showcase.LexerCore.Helpers,
    `Validator.Lower.FragmentV1Alloc.Literal, `Validator.Lower.FragmentV1Alloc.MetadataLiteral]
  let env ← getEnv
  let mut checked : Nat := 0
  for (name, info) in env.checked.get.constants.toList do
    let owner := match env.getModuleIdxFor? name with
      | some index => env.header.moduleNames[index.toNat]!
      | none => env.mainModule
    if modules.contains owner then
      checked := checked+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "owned declaration contains an admission: {name}"
      if let .axiomInfo _ := info then
        throwError "owned declaration adds an axiom: {name}"
  logInfo m!"Owned module audit: {checked} declarations, no direct admissions or added axioms"
  let sources ← checkKernelSources "Validator"
  logInfo m!"Kernel-option audit: {sources} Lean sources checked"

end Validator.S3.Audit
