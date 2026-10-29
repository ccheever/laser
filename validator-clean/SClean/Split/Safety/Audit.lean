import SClean.Split.Safety.Proof
import S4V2R.SourceAudit

/-!
[observed] The commands below ask Lean for the actual transitive axioms of
the closed row and its two global source-provenance ingredients.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the safety lane's complete kernel dependency boundary.
-/
namespace SClean.Split.Safety
open Lean Elab Command
set_option Elab.async false
set_option maxHeartbeats 0
set_option maxRecDepth 1000000

#check (proof : SClean.Split.SafetyRow)
#print axioms SClean.Split.Safety.proof
#print axioms SClean.Split.Safety.source_caller_range
#print axioms SClean.Split.Safety.source_pool_bound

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
    if owner.toString.startsWith "SClean.Split.Safety." then
      declarations := declarations+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "safety declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "safety declaration adds an axiom: {name}"
      if let .thmInfo _ := info then
        theorems := theorems+1
        for axiomName in ← collectAxioms name do
          unless standard.contains axiomName do throwError "{name}: unexpected axiom {axiomName}"
  logInfo m!"Safety admission audit: 0; {declarations} declarations; {theorems} theorems; standard axioms only"
  let files ← S4V2R.Audit.leanSources "SClean/Split/Safety"
  for file in files do S4V2R.Audit.checkKernelText file (← IO.FS.readFile file)
  logInfo m!"Safety kernel-source audit: {files.size} local Lean sources checked"

end SClean.Split.Safety
