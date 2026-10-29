import STune.Split.Values.Proof
import S4V2R.SourceAudit

/-!
[inferred] The frozen package audit imports the frozen assembly, so its
import closure does not include this lane. Apply the same kernel and override
checks to the environment containing the closed values theorem as well.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the actual new proof closure.
-/
namespace STune.Split.Values
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

private def auditDependencies (info : ConstantInfo) : Array Name :=
  (#[info.type] ++ (info.value? true).toArray).foldl (fun names e => names ++ e.getUsedConstants) #[]

private partial def auditReachable (name : Name) : StateRefT NameSet CommandElabM Unit := do
  if (← get).contains name then return
  modify (·.insert name)
  let info ← getConstInfo name
  for dependency in auditDependencies info do auditReachable dependency

run_cmd do
  S4V2R.Audit.checkKernelOptions (← getOptions)
  let env ← getEnv
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let mut declarations : Nat := 0
  let mut theorems : Nat := 0
  for (name,info) in env.checked.get.constants.toList do
    let owner := match env.getModuleIdxFor? name with
      | some index => env.header.moduleNames[index.toNat]!
      | none => env.mainModule
    if owner.getRoot == `STune then
      declarations := declarations+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "owned declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "owned declaration adds an axiom: {name}"
      if let .thmInfo _ := info then
        theorems := theorems+1
        for axiomName in ← collectAxioms name do
          unless standard.contains axiomName do throwError "{name}: unexpected axiom {axiomName}"
  let (_,closure) ← (auditReachable ``proof).run {}
  for name in closure.toArray do
    if #[`STune,`SClean,`SPromote,`SInline,`Validator,`S4Shape,`S4Homes,`S4V2R,`LaserFragment].contains name.getRoot then
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then
        throwError "project execution override: {name}"
  logInfo m!"Values audit: {declarations} owned declarations, {theorems} theorems, 0 admissions, no added axioms; {closure.size} reachable declarations; no execution overrides"

end STune.Split.Values
