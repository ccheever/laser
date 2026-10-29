import SClean.Split.Memory.Axioms
import SClean.Split.Memory.Cleanup.ActualReads
import SClean.Split.Memory.Cleanup.Additional00
import SClean.Split.Memory.Cleanup.Additional01
import SClean.Split.Memory.Cleanup.Additional02
import SClean.Split.Memory.Cleanup.Additional03
import SClean.Split.Memory.Cleanup.Additional04
import SClean.Split.Memory.Cleanup.Additional05
import SClean.Split.Memory.Cleanup.Additional06
import SClean.Split.Memory.Cleanup.Additional07
import SClean.Split.Memory.Cleanup.Additional08
import SClean.Split.Memory.Cleanup.Additional09
import SClean.Split.Memory.Cleanup.Additional10
import SClean.Split.Memory.Cleanup.Additional11
import SClean.Split.Memory.Cleanup.Additional12
import SClean.Split.Memory.Cleanup.Additional13
import SClean.Split.Memory.Cleanup.Additional14
import SClean.Split.Memory.Cleanup.Additional15
import SClean.Split.Memory.Cleanup.Additional16
import SClean.Split.Memory.Cleanup.Additional17
import SClean.Split.Memory.Cleanup.Additional18
import SClean.Split.Memory.Cleanup.Additional19
import SClean.Split.Memory.Cleanup.Additional20
import SClean.Split.Memory.Cleanup.Additional21
import SClean.Split.Memory.Cleanup.Additional22
import SClean.Split.Memory.Cleanup.Additional23
import SClean.Split.Memory.Cleanup.Additional24
import SClean.Split.Memory.Cleanup.Additional25
import SClean.Split.Memory.Cleanup.Additional26
import SClean.Split.Memory.Cleanup.Additional27
import SClean.Split.Memory.Cleanup.Additional28
import SClean.Split.Memory.Cleanup.Additional29
import SClean.Split.Memory.Cleanup.Additional30
import SClean.Split.Memory.Cleanup.Additional31
import SClean.Split.Memory.Cleanup.Additional32
import SClean.Split.Memory.Cleanup.Additional33
import SClean.Split.Memory.Cleanup.Additional34
import SClean.Split.Memory.Cleanup.Additional35
import SClean.Split.Memory.Cleanup.Additional36
import SClean.Split.Memory.Cleanup.Additional37
import SClean.Split.Memory.Cleanup.Additional38
import SClean.Split.Memory.Cleanup.Additional39
import SClean.Split.Memory.Cleanup.Additional40
import SClean.Split.Memory.Cleanup.Additional41
import SClean.Split.Memory.Cleanup.Additional42
import SClean.Split.Memory.Cleanup.Additional43
import SClean.Split.Memory.Cleanup.Additional44
import SClean.Split.Memory.Cleanup.Additional45
import SClean.Split.Memory.Cleanup.Additional46
import SClean.Split.Memory.Cleanup.Additional47
import SClean.Split.Memory.Cleanup.Additional48
import SClean.Split.Memory.Cleanup.Additional49
import SClean.Split.Memory.Cleanup.Additional50
import SClean.Split.Memory.Cleanup.Additional51
import SClean.Split.Memory.Cleanup.Additional52
import SClean.Split.Memory.Cleanup.Additional53
import SClean.Split.Memory.Cleanup.Additional54
import SClean.Split.Memory.Cleanup.Additional55
import SClean.Split.Memory.Cleanup.Additional56
import SClean.Split.Memory.Cleanup.AdditionalFacts
import SClean.Split.Memory.Cleanup.Certified
import SClean.Split.Memory.Cleanup.ControlTransitions
import SClean.Split.Memory.Cleanup.ControlUses
import SClean.Split.Memory.Cleanup.Cursor
import SClean.Split.Memory.Cleanup.Enter
import SClean.Split.Memory.Cleanup.Form
import SClean.Split.Memory.Cleanup.FormFacts
import SClean.Split.Memory.Cleanup.Internal
import SClean.Split.Memory.Cleanup.Invariant
import SClean.Split.Memory.Cleanup.LiveOperands
import SClean.Split.Memory.Cleanup.LoadMode
import SClean.Split.Memory.Cleanup.LoadModeTrace
import SClean.Split.Memory.Cleanup.Local
import SClean.Split.Memory.Cleanup.Machine
import SClean.Split.Memory.Cleanup.MachineNext
import SClean.Split.Memory.Cleanup.MemoryFrames
import SClean.Split.Memory.Cleanup.MemoryStep
import SClean.Split.Memory.Cleanup.Metadata
import SClean.Split.Memory.Cleanup.Optional
import SClean.Split.Memory.Cleanup.OrdinaryCases
import SClean.Split.Memory.Cleanup.OriginsADR
import SClean.Split.Memory.Cleanup.OriginsForms
import SClean.Split.Memory.Cleanup.OriginsOrdinary
import SClean.Split.Memory.Cleanup.OriginsPaired
import SClean.Split.Memory.Cleanup.OriginsSpecial
import SClean.Split.Memory.Cleanup.OriginsStep
import SClean.Split.Memory.Cleanup.OriginsUnknown
import SClean.Split.Memory.Cleanup.PairFacts
import SClean.Split.Memory.Cleanup.Path
import SClean.Split.Memory.Cleanup.PositionFacts
import SClean.Split.Memory.Cleanup.Prefix
import SClean.Split.Memory.Cleanup.Progress
import SClean.Split.Memory.Cleanup.Reads
import SClean.Split.Memory.Cleanup.Reify
import SClean.Split.Memory.Cleanup.RowFacts
import SClean.Split.Memory.Cleanup.RowStep
import SClean.Split.Memory.Cleanup.Semantic
import SClean.Split.Memory.Cleanup.Sequential
import SClean.Split.Memory.Cleanup.SuccessorSyntax
import SClean.Split.Memory.FreshRead
import SClean.Split.Memory.Invariant
import SClean.Split.Memory.Operands
import SClean.Split.Memory.Proof
import SClean.Split.Memory.ReadProvenance
import SClean.Split.Memory.Reads
import SClean.Split.Memory.ReplayAssign
import SClean.Split.Memory.ReplayBranchMasks
import SClean.Split.Memory.ReplayBranches
import SClean.Split.Memory.ReplayControl
import SClean.Split.Memory.ReplayFields
import SClean.Split.Memory.ReplayForm
import SClean.Split.Memory.ReplayFormFacts
import SClean.Split.Memory.ReplayLinkMemory
import SClean.Split.Memory.ReplayLinks
import SClean.Split.Memory.ReplayLoadRegisters
import SClean.Split.Memory.ReplayMemory
import SClean.Split.Memory.ReplayMemoryRows
import SClean.Split.Memory.ReplayMemoryShape
import SClean.Split.Memory.ReplayNormalMemory
import SClean.Split.Memory.ReplayOffset
import SClean.Split.Memory.ReplayPath
import SClean.Split.Memory.ReplayPermission
import SClean.Split.Memory.ReplayPrefix
import SClean.Split.Memory.ReplayPure
import SClean.Split.Memory.ReplayPureRows
import SClean.Split.Memory.ReplayPureStep
import SClean.Split.Memory.ReplayReads
import SClean.Split.Memory.ReplaySequential
import SClean.Split.Memory.ReplaySpecial
import SClean.Split.Memory.ReplayState
import SClean.Split.Memory.ReplayStep
import SClean.Split.Memory.Source.GuardHistory
import SClean.Split.Memory.Source.GuardPath
import SClean.Split.Memory.Source.GuardPredecessors
import SClean.Split.Memory.Source.InitialGhost
import SClean.Split.Memory.Source.PoolAddress
import SClean.Split.Memory.Source.ReadonlyPool
import SClean.Split.Memory.Source.SourceForm
import SClean.Split.Memory.Source.SourceGuard
import SClean.Split.Memory.Source.SourceOrigins
import SClean.Split.Memory.Source.SourcePath
import SClean.Split.Memory.Source.SourceStep
import SClean.Split.Memory.SourceCopy
import SClean.Split.Memory.SourceTwin
import SClean.Split.Memory.StoreComplete
import SClean.Split.Memory.StoreFacts00
import SClean.Split.Memory.StoreFacts01
import SClean.Split.Memory.StoreFacts02
import SClean.Split.Memory.StoreFacts03
import SClean.Split.Memory.StoreFacts04
import SClean.Split.Memory.StoreFacts05
import SClean.Split.Memory.StoreFacts06
import SClean.Split.Memory.StoreFacts07
import SClean.Split.Memory.StoreFacts08
import SClean.Split.Memory.StoreRows
import SClean.Split.Memory.StoreShape
import SClean.Split.Memory.Stores
import SClean.Split.Memory.Trace
import SClean.Axioms
import SClean.StatementPins
import S4V2R.SourceAudit

/-!
[observed] Check every owned declaration and the complete dependency closure of
all owned theorems. If the requested headline is absent, report that explicitly:
a zero-admission supporting library is not an unconditional image refinement.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exact admissions, axiom, override and source-option audit.
-/
namespace SClean.Split.Memory.Audit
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
  unless env.contains `SClean.Split.Memory.proof do throwError "Closed memory row is absent"
  logInfo "Closed SClean.Split.Memory.proof is present and included in the exact owned theorem audit"
  let auditFile ← IO.FS.realPath (← getFileName)
  let root := auditFile.parent.get!.parent.get!.parent.get!.parent.get!.parent.get!
  logInfo m!"Kernel-source audit root: {root}"
  let files ← sources (root / "validator-clean/SClean")
  for file in files do S4V2R.Audit.checkKernelText file (← IO.FS.readFile file)
  let lake ← IO.FS.readFile (root / "validator-clean/lakefile.toml")
  let memory := "moreLeanArgs = [\"-M\", \"30000\"]"
  unless (lake.splitOn memory).length == 2 do throwError "unexpected memory-limit option"
  S4V2R.Audit.checkLakeOptions (lake.replace memory "")
  logInfo m!"Kernel-source audit: {files.size} Lean sources checked"

end SClean.Split.Memory.Audit
