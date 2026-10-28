import SInline.All
import S4V2R.SourceAudit

/-!
[observed] Audit the unconditional inline image refinement, its compilation
and all owned declarations. The final headline is included in the exact
axiom and implementation-override closure.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — no admissions, added axioms, execution overrides or skipped kernel checks.
-/
#print axioms SInline.lexer_inline_recipe_refines
#print axioms SInline.call_substitution_with_source
#print axioms SInline.Sites.emit_call_equivalent
#print axioms SInline.Punct.call_equivalent
#print axioms SInline.Ident.call_equivalent
#print axioms SInline.call_substitution
#print axioms SInline.Sites.emit_call_replacement
#print axioms SInline.Punct.inline_call
#print axioms SInline.Ident.inline_call
#print axioms SInline.body_substitution
#print axioms SInline.Snapshots.execute
#print axioms SInline.Emit.body
#print axioms SInline.recipe_compiles

#print axioms SInline.RootInitialization.initialization
#print axioms SInline.RootPhysicalExit.replay
#print axioms SInline.ScanInitialization.initialization
#print axioms SInline.ScanAdmission.body
#print axioms SInline.ScanAdmission.exit
#print axioms SInline.ScanWhiteRoute.whitespace
#print axioms SInline.ScanCommentRoute.comment
#print axioms SInline.RootFirstHalf.first_half
#print axioms SInline.RootSearch.search_checked
#print axioms SInline.RootTrim.trim_direct
#print axioms SInline.RewriteSound.execute
#print axioms SInline.ScanSync.of_frozen
#print axioms SInline.ScalarPair.scalar_pair
#print axioms SInline.ScalarEntries.read_runs

#print axioms SInline.RootNormal.physical

#print axioms SInline.RootInlineEmit.call_resources

#print axioms SInline.RootEmitPair.call

#print axioms SInline.RootSnapshotCopy.snapshot_joint

#print axioms SInline.ExtendReadStores.readStores

#print axioms SInline.root_indentation_of_scan
#print axioms SInline.recipe_refines_of_scan
#print axioms SInline.RootScan.calls
#print axioms SInline.RootReplay.replay_of_rows
#print axioms SInline.RootRefusal.replay
#print axioms SInline.RootEofStage.replay
#print axioms SInline.RootSuccessStage.replay
#print axioms SInline.RootFinal.replay
#print axioms SInline.RootIndentation.Pop.replay
#print axioms SInline.RootIndentation.Dedent.replay
#print axioms SInline.RootIndentation.Clear.replay
#print axioms SInline.FocusAppend.execute
#print axioms SInline.FocusRewrite.execute

#print axioms SInline.ScanFinished.natural
#print axioms SInline.ScanFinished.comment
#print axioms SInline.ScanLoop.loop_result
#print axioms SInline.scan_refines_of_routes
#print axioms SInline.recipe_refines_of_routes
#print axioms SInline.recipe_refines_of_loaded_routes
#print axioms SInline.ScanLoaded.load
#print axioms SInline.ScanControl.pair
#print axioms SInline.ScanFront.nonslash
#print axioms SInline.ScanColumn.column_pair
#print axioms SInline.ScanEntry.nonslash
#print axioms SInline.ScanSelect.pair
#print axioms SInline.ScanTasks.seq_pair
#print axioms SInline.CorePureControl.execute
#print axioms SInline.ScanNondash.route
#print axioms SInline.ScanDecimalEntry.enter
#print axioms SInline.ScanQuotedEntry.quoted_entry
#print axioms SInline.ScanCommitPrepare.prepare
#print axioms SInline.ScanCommitTarget.execute
#print axioms SInline.ScanFrozenEmitModel.bytes
#print axioms SInline.ScanCommitFacts.prepare
#print axioms SInline.ScanCandidate.inputs
#print axioms SInline.ScanCandidate.memory
#print axioms SInline.ScanCommitPair.execute

#print axioms SInline.ScanCommit.replay

#print axioms SInline.MaskEffect.effect
#print axioms SInline.ScanTokenRows.loaded
#print axioms SInline.recipe_refines_of_token_rows
#print axioms SInline.ScanIdentAssign.assign
#print axioms SInline.Ident.call_equivalent_with_effect
#print axioms SInline.Ident.Caller.equivalent_with_effect
#print axioms SInline.ScanIdentCall.call
#print axioms SInline.ScanNondashPositive.candidate
#print axioms SInline.ScanNondashPositive.replay
#print axioms SInline.Remaining.identifier
#print axioms SInline.recipe_refines_of_remaining
#print axioms SInline.ScanPunctCall.call

#print axioms SInline.ScanPunctEntry.enter
#print axioms SInline.ExtendSymbolic.read
#print axioms SInline.ScanRead.pair
#print axioms SInline.ScanPunctRead.read
#print axioms SInline.ScanPunctInvoke.invoke
#print axioms SInline.ScanCandidateLocal.of_local
#print axioms SInline.ScanPunctTail.tail
#print axioms SInline.ScanPunctBody.execute
#print axioms SInline.Remaining.other_identifier

namespace SInline.Audit
open Lean Elab Command
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

private def roots : Array Name := #[
  ``SInline.lexer_inline_recipe_refines,
  ``SInline.ScanPunctEntry.enter,
  ``SInline.ExtendSymbolic.read,
  ``SInline.ScanRead.pair,
  ``SInline.ScanPunctRead.read,
  ``SInline.ScanPunctInvoke.invoke,
  ``SInline.ScanCandidateLocal.of_local,
  ``SInline.ScanPunctTail.tail,
  ``SInline.ScanPunctBody.execute,
  ``SInline.Remaining.other_identifier,

  ``SInline.MaskEffect.effect,
  ``SInline.ScanTokenRows.loaded,
  ``SInline.recipe_refines_of_token_rows,
  ``SInline.ScanIdentAssign.assign,
  ``SInline.Ident.call_equivalent_with_effect,
  ``SInline.Ident.Caller.equivalent_with_effect,
  ``SInline.ScanIdentCall.call,
  ``SInline.ScanNondashPositive.candidate,
  ``SInline.ScanNondashPositive.replay,
  ``SInline.Remaining.identifier,
  ``SInline.recipe_refines_of_remaining,
  ``SInline.ScanPunctCall.call,
  ``SInline.ScanCommit.replay,
  ``SInline.ScanFinished.natural,
  ``SInline.ScanFinished.comment,
  ``SInline.ScanLoop.loop_result,
  ``SInline.scan_refines_of_routes,
  ``SInline.recipe_refines_of_routes,
  ``SInline.recipe_refines_of_loaded_routes,
  ``SInline.ScanLoaded.load,
  ``SInline.ScanControl.pair,
  ``SInline.ScanFront.nonslash,
  ``SInline.ScanColumn.column_pair,
  ``SInline.ScanEntry.nonslash,
  ``SInline.ScanSelect.pair,
  ``SInline.ScanTasks.seq_pair,
  ``SInline.CorePureControl.execute,
  ``SInline.ScanNondash.route,
  ``SInline.ScanDecimalEntry.enter,
  ``SInline.ScanQuotedEntry.quoted_entry,
  ``SInline.ScanCommitPrepare.prepare,
  ``SInline.ScanCommitTarget.execute,
  ``SInline.ScanFrozenEmitModel.bytes,
  ``SInline.ScanCommitFacts.prepare,
  ``SInline.ScanCandidate.inputs,
  ``SInline.ScanCandidate.memory,
  ``SInline.ScanCommitPair.execute,
  ``SInline.root_indentation_of_scan,
  ``SInline.recipe_refines_of_scan,
  ``SInline.RootScan.calls,
  ``SInline.RootReplay.replay_of_rows,
  ``SInline.RootRefusal.replay,
  ``SInline.RootEofStage.replay,
  ``SInline.RootSuccessStage.replay,
  ``SInline.RootFinal.replay,
  ``SInline.RootIndentation.Pop.replay,
  ``SInline.RootIndentation.Dedent.replay,
  ``SInline.RootIndentation.Clear.replay,
  ``SInline.FocusAppend.execute,
  ``SInline.FocusRewrite.execute,

  ``SInline.ExtendReadStores.readStores,
  ``SInline.RootSnapshotCopy.snapshot_joint,
  ``SInline.RootEmitPair.call,
  ``SInline.RootInlineEmit.call_resources,
  ``SInline.RootNormal.physical,
  ``SInline.RootInitialization.initialization,
  ``SInline.RootPhysicalExit.replay,
  ``SInline.ScanInitialization.initialization,
  ``SInline.ScanAdmission.body,
  ``SInline.ScanAdmission.exit,
  ``SInline.ScanWhiteRoute.whitespace,
  ``SInline.ScanCommentRoute.comment,
  ``SInline.RootFirstHalf.first_half,
  ``SInline.RootSearch.search_checked,
  ``SInline.RootTrim.trim_direct,
  ``SInline.RewriteSound.execute,
  ``SInline.ScanSync.of_frozen,
  ``SInline.ScalarPair.scalar_pair,
  ``SInline.ScalarEntries.read_runs,``SInline.constants_eq,``SInline.entry_eq,``SInline.layouts_eq,
  ``SInline.call_substitution_with_source,``SInline.Sites.emit_call_equivalent,
  ``SInline.Sites.emit00_equivalent,``SInline.Sites.emit01_equivalent,``SInline.Sites.emit02_equivalent,
  ``SInline.Sites.emit03_equivalent,``SInline.Sites.emit04_equivalent,``SInline.Sites.emit05_equivalent,``SInline.Sites.emit06_equivalent,
  ``SInline.Punct.call_equivalent,``SInline.Ident.call_equivalent,``SInline.RootProjection.state_pair,
  ``SInline.recipe_refines_of_source_transport,``SInline.call_substitution,``SInline.Sites.emit_call_replacement,``SInline.Punct.inline_call,``SInline.Ident.inline_call,
  ``SInline.inline_scan_body,``SInline.inline_root_body,
  ``SInline.body_substitution,``SInline.Snapshots.execute,``SInline.Emit.body,``SInline.recipe_compiles]

private def genericOwners : Array Name := #[
  `SInline.HomeExtension.State,
  `SInline.HomeExtension.Statements,
  `SInline.HomeExtension.NoAllocation,
  `SInline.HomeExtension.Steps,
  `SInline.HomeExtension.ReadPath,
  `SInline.MaskEffect,
  `SInline.Arguments,
  `SInline.BorrowedEntries,
  `SInline.BorrowedNested,
  `SInline.BorrowedRuns,
  `SInline.CallLaw,
  `SInline.CallSubstitution,
  `SInline.Cells,
  `SInline.CodeContext,
  `SInline.ControlEmbed,
  `SInline.ControlLift,
  `SInline.ControlPureRewrite,
  `SInline.CorePureControl,
  `SInline.CoreReadRewrite,
  `SInline.Cps,
  `SInline.Environments,
  `SInline.Expression,
  `SInline.ExtendControl,
  `SInline.ExtendLocals,
  `SInline.ExtendMemory,
  `SInline.ExtendReadStores,
  `SInline.ExtendSymbolic,
  `SInline.FocusAppend,
  `SInline.FocusRewrite,
  `SInline.MemoryContext,
  `SInline.Operational,
  `SInline.PureCall,
  `SInline.PureEmbed,
  `SInline.PureRewrite,
  `SInline.ReadRewrite,
  `SInline.ReadRoots,
  `SInline.ReadSupport,
  `SInline.RewriteSound,
  `SInline.Snapshots,
  `SInline.SourceCall,
  `SInline.StoreEffects,
  `SInline.Stores,
  `SInline.Substitution,
  `SInline.SymbolicAlpha,
  `SInline.TrackedRewrite]

private def dependencies (info : ConstantInfo) : Array Name :=
  let expressions := #[info.type] ++ (info.value? true).toArray
  let names := expressions.foldl (fun acc e => acc ++ e.getUsedConstants) #[]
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

run_cmd do
  S4V2R.Audit.checkKernelOptions (← getOptions)
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let mut closure : NameSet := {}
  for root in roots do
    let axioms ← collectAxioms root
    for dependency in axioms do
      unless standard.contains dependency do throwError "{root}: unexpected axiom {dependency}"
    closure := (← (reachable root).run closure).2
  let env ← getEnv
  let mut checked : Nat := 0
  let mut generic : Nat := 0
  let mut integration : Nat := 0
  let mut sites : Nat := 0
  let mut compilation : Nat := 0
  for (name,info) in env.checked.get.constants.toList do
    let owner := match env.getModuleIdxFor? name with
      | some i => env.header.moduleNames[i.toNat]!
      | none => env.mainModule
    if owner.getRoot == `SInline then
      checked := checked+1
      if info.type.hasSorry || (info.value? true).any (·.hasSorry) then
        throwError "owned declaration contains an admission: {name}"
      if let .axiomInfo _ := info then throwError "owned declaration adds an axiom: {name}"
      if name.getRoot == `SInline then
        if let .thmInfo _ := info then
          if name.toString.startsWith "SInline.Stage." || owner == `SInline.Compilation then
            compilation := compilation+1
          else if owner == `SInline.Instances || owner == `SInline.Sites then sites := sites+1
          else if genericOwners.contains owner then generic := generic+1
          else integration := integration+1
  logInfo m!"Exact owned admission audit: 0; {checked} declarations, no added axioms"
  logInfo m!"Named theorem counts: generic/shared {generic}, helper/caller integration {integration}, literal/site certificates {sites}, compilation {compilation}"
  let mut overrides := #[]
  for name in closure.toArray do
    if name.getRoot == `SInline || name.getRoot == `Validator || name.getRoot == `S4Shape ||
        name.getRoot == `S4Homes || name.getRoot == `S4V2R || name.getRoot == `LaserFragment then
      if (Compiler.getImplementedBy? env name).isSome || isExtern env name then overrides := overrides.push name
  unless overrides.isEmpty do throwError "project execution overrides: {overrides.toList}"
  logInfo m!"Implementation audit: {closure.size} reachable declarations, no project overrides"
  let root := S4V2R.Audit.repositoryRoot
  let files ← sources (root / "validator-inline/SInline")
  for file in files do
    S4V2R.Audit.checkKernelText file (← IO.FS.readFile file)
  let lake ← IO.FS.readFile (root / "validator-inline/lakefile.toml")
  let memory := "moreLeanArgs = [\"-M\", \"30000\"]"
  unless (lake.splitOn memory).length == 2 do throwError "unexpected memory-limit option"
  S4V2R.Audit.checkLakeOptions (lake.replace memory "")
  logInfo m!"Kernel-source audit: {files.size} new Lean sources checked"

end SInline.Audit
