import S6Final.StatementPins
import S4V2R.SourceAudit
import SInline.Integration.Sources

/-!
[inferred] Audit the exact empty admission set over all thirteen headlines,
including opaque bodies and inductive constructors. No proof is accepted from
an executable override. Source API checks reuse the existing S4 scanner.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exact S6 statements, admissions and standard axioms only.
-/
#print axioms S6.source_refines
#print axioms S6Final.s3_source_refines
#print axioms S6Final.s4homes_source_refines
#print axioms S6Final.s4recipe_source_refines
#print axioms S6Final.s4lite_source_refines
#print axioms S6Final.s4v2_source_refines
#print axioms S6Final.inline_source_refines
#print axioms S6Final.promote_source_refines
#print axioms S6Final.clean_source_refines
#print axioms S6Final.tune_source_refines
#print axioms S6Final.shape_source_refines
#print axioms S6Final.dscan_source_refines
#print axioms S6Final.layout_source_refines

namespace S6Final.Audit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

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

private partial def reachable (name : Name) : StateRefT NameSet CommandElabM Unit := do
  if (← get).contains name then return
  modify (·.insert name)
  for dependency in dependencies (← checkedInfo name) do reachable dependency

private def standard : Array Name := #[``propext, ``Classical.choice, ``Quot.sound]
private def expectedOpen : Array Name := #[]

private def checkExactAdmissions (actual : Array Name) : CommandElabM Unit := do
  unless actual.qsort Name.lt == expectedOpen.qsort Name.lt do
    throwError "S6 admission mismatch: expected {expectedOpen.toList}, reached {actual.toList}"

private def projectModule (name : Name) : Bool :=
  #[`Validator, `LaserFragment, `S4Homes, `S4Shape, `S4V2R, `ShapeRewrite,
    `SInline, `SPromote, `SClean, `STune, `SShape, `SDscan, `Layout, `S6, `S6Final].contains name.getRoot

run_cmd do
  S4V2R.Audit.checkKernelOptions (← getOptions)
  statementPins
  statementPinRegressions
  let rejected ← try checkExactAdmissions #[`unlistedAdmission]; pure false catch _ => pure true
  unless rejected do throwError "exact admission regression accepted a nonempty set"
  let mut closure : NameSet := {}
  for (name, _) in headlinePins do
    let axioms ← collectAxioms name
    unless axioms.qsort Name.lt == standard.qsort Name.lt do
      throwError "{name}: expected exactly the standard three axioms, reached {axioms.toList}"
    closure := (← (reachable name).run closure).2
  let env ← getEnv
  let mut actualOpen : Array Name := #[]
  for name in closure.toArray.qsort Name.lt do
    let info ← checkedInfo name
    if (expressions info).any (·.hasSorry) then actualOpen := actualOpen.push name
    if let .axiomInfo _ := info then
      unless standard.contains name do throwError "reachable added axiom: {name}"
    let owner := match env.getModuleIdxFor? name with
      | some i => env.header.moduleNames[i.toNat]!
      | none => env.mainModule
    if projectModule owner || projectModule name then
      if let some implementation := Compiler.getImplementedBy? env name then
        throwError "{name}: implementation override {implementation}"
      if isExtern env name then throwError "{name}: external override"
  checkExactAdmissions actualOpen
  logInfo m!"Exact admission audit: {actualOpen.size} declarations match expectedOpen"
  logInfo m!"Implementation audit: {closure.size} reachable declarations, no project overrides"
  let mut owned : Nat := 0
  for (name, info) in env.checked.get.constants.toList do
    let owner := match env.getModuleIdxFor? name with
      | some i => env.header.moduleNames[i.toNat]!
      | none => env.mainModule
    if #[`S6, `S6Final].contains owner.getRoot then
      owned := owned+1
      if (expressions info).any (·.hasSorry) then
        throwError "owned declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "owned declaration adds an axiom: {name}"
  logInfo m!"Owned module audit: {owned} declarations, no direct admissions or added axioms"
  -- Resolve the current source location; copied build caches cannot select a
  -- different checkout for this audit's file checks.
  let file ← IO.FS.realPath (← getFileName)
  let root := file.parent.get!.parent.get!.parent.get!
  SInline.Integration.sourceInventoryRegressions
  let packages := #["validator", "validator-s4homes", "validator-s4shape", "validator-s4v2r",
    "validator-s6", "validator-s6final", "validator-inline", "validator-promote",
    "validator-clean", "validator-tune", "validator-shape", "validator-dscan", "validator-layout"]
  for package in packages do
    let config ← IO.FS.readFile (root / package / "lakefile.toml")
    let memory := if package == "validator-tune" then "55000" else "30000"
    let allowed := "moreLeanArgs = [\"-M\", \"" ++ memory ++ "\"]"
    let expected := if package == "validator-s4shape" then 2
      else if #["validator", "validator-s4homes", "validator-s6"].contains package then 0 else 1
    unless (config.splitOn allowed).length == expected+1 do
      throwError "unexpected memory-limit options in {package}/lakefile.toml"
    S4V2R.Audit.checkLakeOptions (config.replace allowed "")
  let sources ← SInline.Integration.sourceFiles root
    (packages ++ #["showcase/lexer/fragment/ir", "showcase/lexer/arm-d/experiments"])
  SInline.Integration.checkImportedSources root
    (packages ++ #["showcase/lexer/fragment/ir", "showcase/lexer/arm-d/experiments"]) (← getEnv)
  for path in sources do
    S4V2R.Audit.checkKernelText path (← IO.FS.readFile (root / path))
  logInfo m!"Kernel-source audit: {sources.size} Lean sources checked"

end S6Final.Audit
