import SClean.Split.Values.Proof
import SClean.Axioms
import SClean.StatementPins
import S4V2R.SourceAudit

/-!
[observed] Lane-local execution of the package audit with Values.proof imported.
[inferred] Check every owned declaration and the complete dependency closure of
all owned theorems. If the requested headline is absent, report that explicitly:
a zero-admission supporting library is not an unconditional image refinement.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exact admissions, axiom, override and source-option audit.
-/
namespace SClean.Split.Values.Audit
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

private def dependencies (info : ConstantInfo) : Array Name :=
  let expressions := #[info.type] ++ (info.value? true).toArray
  let names := expressions.foldl (fun acc expression => acc ++ expression.getUsedConstants) #[]
  match info with
  | .inductInfo value => names ++ value.ctors.toArray
  | _ => names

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

private def literalOwner (name : Name) : Bool :=
  let owner := name.toString
  #["SClean.BlockFacts", "SClean.FlowFacts", "SClean.CertificateChecks", "SClean.CertificateSound",
    "SClean.DecodeFacts", "SClean.DecodeAssembly", "SClean.PositionFacts", "SClean.PositionChecks",
    "SClean.DemandFacts", "SClean.LinkFacts", "SClean.SafetyFacts", "SClean.PureFormsFacts",
    "SClean.TargetDemandFacts", "SClean.TargetDemandChecks", "SClean.TargetDemandComplete", "SClean.DataDemandFacts",
    "SClean.ImagePlacement", "SClean.BlockCount", "SClean.RowCoverage", "SClean.RowCoverageParts",
    "SClean.SourceDemand", "SClean.LinkChunks", "SClean.PureChunks", "SClean.SafetyChunks",
    "SClean.SourceDataChunks", "SClean.TargetDataChunks", "SClean.ReadShapeFacts", "SClean.ReadChunks",
    "SClean.BorrowedReadFacts", "SClean.BorrowedReadComplete"].any (fun stem => owner.startsWith stem)

run_cmd do
  S4V2R.Audit.checkKernelOptions (← getOptions)
  let env ← getEnv
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let mut closure : NameSet := {}
  let mut checked : Nat := 0
  let mut generic : Nat := 0
  let mut sites : Nat := 0
  for (name,info) in env.checked.get.constants.toList do
    let owner := match env.getModuleIdxFor? name with
      | some index => env.header.moduleNames[index.toNat]!
      | none => env.mainModule
    if owner.getRoot == `SClean then
      checked := checked+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "owned declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "owned declaration adds an axiom: {name}"
      if let .thmInfo _ := info then
        for axiomName in ← collectAxioms name do
          unless standard.contains axiomName do throwError "{name}: unexpected axiom {axiomName}"
        closure := (← (reachable name).run closure).2
        if name.getRoot == `SClean then
          if literalOwner owner then sites := sites+1 else generic := generic+1
  logInfo m!"Exact owned admission audit: 0; {checked} declarations; no added axioms"
  logInfo m!"Named theorem counts (classified by owning module; generated private names excluded): generic/shared {generic}; literal/integration {sites}"
  for name in closure.toArray do
    if #[`SClean,`SPromote,`SInline,`Validator,`S4Shape,`S4Homes,`S4V2R,`LaserFragment].contains name.getRoot then
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then
        throwError "project execution override: {name}"
  logInfo m!"Implementation audit: {closure.size} reachable declarations; no project overrides"
  if env.contains `SClean.lexer_clean_refines then
    logInfo "Requested unconditional headline is present; it is included in the owned theorem audit"
  else
    logWarning "Requested unconditional headline is absent; this is a supporting-library audit only"
  let root := S4V2R.Audit.repositoryRoot
  let files ← sources (root / "validator-clean/SClean")
  for file in files do S4V2R.Audit.checkKernelText file (← IO.FS.readFile file)
  let lake ← IO.FS.readFile (root / "validator-clean/lakefile.toml")
  let memory := "moreLeanArgs = [\"-M\", \"30000\"]"
  unless (lake.splitOn memory).length == 2 do throwError "unexpected memory-limit option"
  S4V2R.Audit.checkLakeOptions (lake.replace memory "")
  logInfo m!"Kernel-source audit: {files.size} Lean sources checked"

end SClean.Split.Values.Audit
