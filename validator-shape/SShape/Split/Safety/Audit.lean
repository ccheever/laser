import SShape.Split.Safety.Proof
import S4V2R.SourceAudit

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit this lane's complete closed theorem and its independently owned declarations.
namespace SShape.Split.Safety.Audit
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

private def dependencies (info : ConstantInfo) : Array Name :=
  (#[info.type] ++ (info.value? true).toArray).foldl (fun names expression => names ++ expression.getUsedConstants) #[]

private partial def reachable (name : Name) : StateRefT NameSet CommandElabM Unit := do
  if (← get).contains name then return
  modify (·.insert name)
  for dependency in dependencies (← getConstInfo name) do reachable dependency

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
    if (`SShape.Split.Safety).isPrefixOf owner then
      declarations := declarations+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "safety declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "safety declaration adds an axiom: {name}"
      if let .thmInfo _ := info then
        theorems := theorems+1
        for axiomName in ← collectAxioms name do
          unless standard.contains axiomName do throwError "{name}: unexpected axiom {axiomName}"
  let (_,closure) ← (reachable ``SShape.Split.Safety.proof).run {}
  for name in closure.toArray do
    if #[`SShape,`STune,`SClean,`SPromote,`SInline,`Validator,`S4Shape,`S4Homes,`S4V2R,`LaserFragment].contains name.getRoot then
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then
        throwError "project execution override: {name}"
  for entry in ← ("SShape/Split/Safety" : System.FilePath).readDir do
    if entry.path.extension == some "lean" then
      S4V2R.Audit.checkKernelText entry.path (← IO.FS.readFile entry.path)
  logInfo m!"Safety audit: {declarations} owned declarations, {theorems} theorems, 0 admissions, no added axioms; {closure.size} reachable declarations; no execution overrides"

#print axioms SShape.Split.Safety.proof
end SShape.Split.Safety.Audit
