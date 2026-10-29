import SShape.StatementPins
import S4V2R.SourceAudit

/-! [observed] Audit every owned theorem and declaration, and the complete
dependency closure of the conditional assembly. A missing headline is an
error.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exact admissions, axioms, implementation and source-option checks.
-/
namespace SShape.Audit
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

private def dependencies (info : ConstantInfo) : Array Name :=
  (#[info.type] ++ (info.value? true).toArray).foldl (fun names e => names ++ e.getUsedConstants) #[]

private partial def reachable (name : Name) : StateRefT NameSet CommandElabM Unit := do
  if (← get).contains name then return
  modify (·.insert name)
  let info ← getConstInfo name
  for dependency in dependencies info do reachable dependency

private partial def sources (directory : System.FilePath) : IO (Array System.FilePath) := do
  let mut result := #[]
  for entry in ← directory.readDir do
    if ← entry.path.isDir then result := result ++ (← sources entry.path)
    else if entry.path.extension == some "lean" then result := result.push entry.path
  return result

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
    if owner.getRoot == `SShape then
      declarations := declarations+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "owned declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "owned declaration adds an axiom: {name}"
      if let .thmInfo _ := info then
        theorems := theorems+1
        for axiomName in ← collectAxioms name do
          unless standard.contains axiomName do throwError "{name}: unexpected axiom {axiomName}"
  let (_,closure) ← (reachable ``Split.lexer_shaped_refines_of_rows).run {}
  for name in closure.toArray do
    if #[`SShape,`STune,`SClean,`SPromote,`SInline,`Validator,`S4Shape,`S4Homes,`S4V2R,`LaserFragment].contains name.getRoot then
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then
        throwError "project execution override: {name}"
  let files ← sources "SShape"
  for file in files do S4V2R.Audit.checkKernelText file (← IO.FS.readFile file)
  let lake ← IO.FS.readFile "lakefile.toml"
  let memory := "moreLeanArgs = [\"-M\", \"30000\"]"
  unless (lake.splitOn memory).length == 2 do throwError "unexpected memory-limit option"
  S4V2R.Audit.checkLakeOptions (lake.replace memory "")
  logInfo m!"Shape audit: {declarations} owned declarations, {theorems} theorems, 0 admissions, no added axioms; {files.size} sources; {closure.size} reachable declarations; no execution overrides"
  unless env.contains `SShape.Split.lexer_shaped_refines_of_rows do
    throwError "four-row shape assembly is absent"
  logInfo "Four-row shape assembly is present; its closure is included in the override audit"

end SShape.Audit
