import SShape.Split.Values.Proof
import SShape.Audit

/-!
[observed] This audit imports the closed values theorem before checking its
owned declarations and the complete execution dependency closure.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the new values proof in addition to the frozen package assembly.
-/
namespace SShape.Split.Values.Audit
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

#print axioms SShape.Split.Values.proof

private def dependencies (info : ConstantInfo) : Array Name :=
  (#[info.type] ++ (info.value? true).toArray).foldl (fun names e => names ++ e.getUsedConstants) #[]

private partial def reachable (name : Name) : StateRefT NameSet CommandElabM Unit := do
  if (← get).contains name then return
  modify (·.insert name)
  let info ← getConstInfo name
  for dependency in dependencies info do reachable dependency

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
    if (`SShape.Split.Values).isPrefixOf owner then
      declarations := declarations+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "values declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "values declaration adds an axiom: {name}"
      if let .thmInfo _ := info then
        theorems := theorems+1
        for axiomName in ← collectAxioms name do
          unless standard.contains axiomName do throwError "{name}: unexpected axiom {axiomName}"
  let (_,closure) ← (reachable ``SShape.Split.Values.proof).run {}
  for name in closure.toArray do
    if #[`SShape,`STune,`SClean,`SPromote,`SInline,`Validator,`S4Shape,`S4Homes,`S4V2R,`LaserFragment].contains name.getRoot then
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then
        throwError "values execution override: {name}"
  logInfo m!"Values audit: {declarations} owned declarations, {theorems} theorems, 0 admissions, no added axioms; {closure.size} reachable declarations; no execution overrides"

end SShape.Split.Values.Audit
