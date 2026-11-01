import SInline.Integration.Context
import SInline.Complete

/-! [inferred] Audit the exact unconditional statement, the new literal proofs,
all owned declarations and the reachable kernel declarations. Existing route
proofs and their statement pins remain imported without changes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the receipt must report actual kernel declarations and an empty admission set.
-/
-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — extend the existing receipt boundary to the proved v2 layout.
namespace SInline.Integration
open Lean Elab Command

private def expressions (info : ConstantInfo) : Array Expr :=
  match info with
  | .quotInfo _ => #[]
  | _ => #[info.type] ++ (info.value? true).toArray

private def checkedInfo (name : Name) : CommandElabM ConstantInfo := do
  let some info := (← getEnv).checked.get.find? name
    | throwError "missing kernel declaration {name}"
  return info

private partial def reachable (name : Name) : StateRefT NameSet CommandElabM Unit := do
  if (← get).contains name then return
  modify (·.insert name)
  let info ← checkedInfo name
  let mut dependencies := (expressions info).foldl (fun names e => names ++ e.getUsedConstants) #[]
  if let .inductInfo value := info then dependencies := dependencies ++ value.ctors.toArray
  for dependency in dependencies do reachable dependency

private def project (name : Name) : Bool :=
  #[`Validator, `LaserFragment, `S4Homes, `S4Shape, `S4V2R, `ShapeRewrite,
    `SInline, `SPromote, `SClean, `STune, `SShape, `SDscan, `Layout].contains name.getRoot

private def checkHeadlineType (actual expected : Expr) : CommandElabM Unit := do
  unless actual == expected do throwError "headline differs from exact unconditional canonical type"

def pinHeadlineExpr (headline : Name) (image : Expr) : CommandElabM Unit := do
  let expected := mkApp2 (mkConst ``Validator.Showcase.FragmentV1.Refines)
    (mkConst ``Validator.Showcase.FragmentV1.lexerS3)
    (mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) image)
  checkHeadlineType (← getConstInfo headline).type expected
  let weakened := mkForall `premise .default (mkConst ``True) expected
  let rejected ← try checkHeadlineType weakened expected; pure false catch _ => pure true
  unless rejected do throwError "added-premise regression failed"
  for target in #[image, mkConst ``Validator.Showcase.FragmentV1.lexerS3] do
    let changed := expected.replace fun e => if e == target then some (mkConst ``True) else none
    unless changed != expected do throwError "canonical substitution did not apply"
    let rejected ← try checkHeadlineType changed expected; pure false catch _ => pure true
    unless rejected do throwError "canonical constant substitution regression failed"
  logInfo "Statement audit: exact unconditional canonical headline; premise and constant substitutions rejected"

def pinHeadline (headline image : Name) : CommandElabM Unit :=
  pinHeadlineExpr headline (mkConst image)

def audit (selection : String) (owner headline : Name) (literals : Array Name) : CommandElabM Unit := do
  S4V2R.Audit.checkKernelOptions (← getOptions)
  let standard := #[``propext, ``Classical.choice, ``Quot.sound]
  unless (← collectAxioms headline).qsort Name.lt == standard.qsort Name.lt do
    throwError "headline requires exactly the standard three axioms"
  let mut closure : NameSet := {}
  for name in #[headline] ++ literals do
    closure := (← (reachable name).run closure).2
  for name in closure.toArray do
    let info ← checkedInfo name
    if (expressions info).any (·.hasSorry) then throwError "reachable admission: {name}"
    if let .axiomInfo _ := info then
      unless standard.contains name do throwError "reachable added axiom: {name}"
    let env ← getEnv
    let moduleName := match env.getModuleIdxFor? name with
      | some i => env.header.moduleNames[i.toNat]!
      | none => env.mainModule
    if project name || project moduleName then
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then
        throwError "project execution override: {name}"
  let mut owned : Nat := 0
  let env ← getEnv
  for (name, info) in env.checked.get.constants.toList do
    let moduleName := match env.getModuleIdxFor? name with
      | some i => env.header.moduleNames[i.toNat]!
      | none => env.mainModule
    if owner.isPrefixOf moduleName then
      owned := owned+1
      if (expressions info).any (·.hasSorry) then throwError "owned admission: {name}"
      if let .axiomInfo _ := info then throwError "owned added axiom: {name}"
  checkImportedSources repositoryRoot (roots selection) env
  let sources ← checkSources selection
  logInfo "Exact admission audit: 0 declarations match the empty admission set"
  logInfo m!"Implementation audit: {closure.size} reachable declarations, no project overrides"
  logInfo m!"Owned module audit: {owned} declarations, no direct admissions or added axioms"
  logInfo m!"Kernel-source audit: {sources} Lean sources checked"

end SInline.Integration
