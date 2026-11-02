/-
Usage, from a built package directory (one process at a time):
  LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ../../_orch/lean-guard.py \
    ../raw/cc0/profile.log /usr/bin/time -l lake env lean --run \
    ../showcase/checking/ReplayProfile.lean TARGET MODE ../raw/cc0/events.tsv
TARGET may be @FILE, one module per line, for a union of library closures.
MODE: import | deps | fresh | toolchain | project | module:Exact.Module | prefix:Module
      | select:FILE (lines: "module Name", "prefix Name", or "decl Name")
Set LEAN_GUARD_GB=90 for fresh/project or any replay expected above 32 GB.
Outputs an event TSV and a .modules.tsv inventory. Nanoseconds use Lean's
monotonic clock. The measured region is kernel addDeclCore, not dependency
traversal, output, or environment import. Unselected declarations are added
WITHOUT checking to model content-hash-cached dependencies; they are never
reported as checked. 'import' loads only, with no replay.

Copyright (c) 2023 Kim Morrison. All rights reserved.
Released under Apache 2.0; see LICENSE-Lean-Replay.txt in this directory.
Authors: Kim Morrison
Adapted from Lean 4.34.1 src/lean/Lean/Replay.lean, 2026-11-02:
added declaration/module selection, timers and event output.
The dependency ordering, skip policy, mutual inductive handling,
and constructor/recursor validation are retained. No proof is constructed.
-/
import Lean.Replay
open Lean

namespace CheckProfile

namespace Replay

structure Context where
  newConstants : Std.HashMap Name ConstantInfo
  modules : Std.HashMap Name Name
  selected : Name → Name → Bool
  out : IO.FS.Handle

structure State where
  env : Kernel.Environment
  remaining : NameSet := {}
  pending : NameSet := {}
  postponedConstructors : NameSet := {}
  postponedRecursors : NameSet := {}

abbrev M := ReaderT Context <| StateRefT State IO

/-- Check if a `Name` still needs processing. If so, move it from `remaining` to `pending`. -/
def isTodo (name : Name) : M Bool := do
  let r := (← get).remaining
  if r.contains name then
    modify fun s => { s with remaining := s.remaining.erase name, pending := s.pending.insert name }
    return true
  else
    return false

/-- Use the current `Environment` to throw a `Kernel.Exception`. -/
def throwKernelException (ex : Kernel.Exception) : M Unit := do
  throw <| .userError <| (← ex.toMessageData {} |>.toString)

/-- Add a declaration, possibly throwing a `Kernel.Exception`. -/
def addDecl (d : Declaration) : M Unit := do
  let ctx ← read
  let n := d.getNames.head!
  let m := ctx.modules[n]?.getD .anonymous
  let checked := ctx.selected m n
  let kind := match d with
    | .defnDecl _ => "def"
    | .thmDecl _ => "theorem"
    | .axiomDecl _ => "axiom"
    | .opaqueDecl _ => "opaque"
    | .inductDecl .. => "inductive"
    | .quotDecl => "quotient"
    | .mutualDefnDecl .. => "mutual"
  let begin ← IO.monoNanosNow
  -- Flush the begin record so an interrupted declaration is still attributable.
  if checked then
    ctx.out.putStrLn s!"begin\t{begin}\t{m}\t{n}\t{kind}"
    ctx.out.flush
  let beginKernel ← IO.monoNanosNow
  let kernelEnv := (← get).env
  let result := if checked then kernelEnv.addDeclCore 0 0 d none
                else kernelEnv.addDeclWithoutChecking d
  match result with
  | .ok env =>
    let finish ← IO.monoNanosNow
    modify fun s => { s with env := env }
    if checked then
      ctx.out.putStrLn s!"end\t{finish}\t{m}\t{n}\t{kind}\t{finish-beginKernel}"
      ctx.out.flush
  | .error ex => throwKernelException ex

mutual
/--
Check if a `Name` still needs to be processed (i.e. is in `remaining`).

If so, recursively replay any constants it refers to,
to ensure we add declarations in the right order.

The construct the `Declaration` from its stored `ConstantInfo`,
and add it to the environment.
-/
partial def replayConstant (name : Name) : M Unit := do
  if ← isTodo name then
    let some ci := (← read).newConstants[name]? | unreachable!
    replayConstants ci.getUsedConstantsAsSet
    -- Check that this name is still pending: a mutual block may have taken care of it.
    if (← get).pending.contains name then
      try
        match ci with
        | .defnInfo   info =>
          addDecl (Declaration.defnDecl   info)
        | .thmInfo    info =>
          -- Ignore duplicate theorems. This code is identical to that in `finalizeImport` before it
          -- added extended duplicates support for the module system, which is not relevant for us
          -- here as we always load all .olean information. We need this case *because* of the module
          -- system -- as we have more data loaded than it, we might encounter duplicate private
          -- theorems where elaboration under the module system would have only one of them in scope.
          if let some (.thmInfo info') := (← get).env.find? ci.name then
            if info.name == info'.name &&
              info.type == info'.type &&
              info.levelParams == info'.levelParams &&
              info.all == info'.all
            then
              return
          addDecl (Declaration.thmDecl    info)
        | .axiomInfo  info =>
          addDecl (Declaration.axiomDecl  info)
        | .opaqueInfo info =>
          addDecl (Declaration.opaqueDecl info)
        | .inductInfo info =>
          let lparams := info.levelParams
          let nparams := info.numParams
          let all ← info.all.mapM fun n => do pure <| ((← read).newConstants[n]!)
          for o in all do
            modify fun s =>
              { s with remaining := s.remaining.erase o.name, pending := s.pending.erase o.name }
          let ctorInfo ← all.mapM fun ci => do
            pure (ci, ← ci.inductiveVal!.ctors.mapM fun n => do
              pure ((← read).newConstants[n]!))
          -- Make sure we are really finished with the constructors.
          for (_, ctors) in ctorInfo do
            for ctor in ctors do
              replayConstants ctor.getUsedConstantsAsSet
          let types : List InductiveType := ctorInfo.map fun ⟨ci, ctors⟩ =>
            { name := ci.name
              type := ci.type
              ctors := ctors.map fun ci => { name := ci.name, type := ci.type } }
          addDecl (Declaration.inductDecl lparams nparams types false)
        -- We postpone checking constructors,
        -- and at the end make sure they are identical
        -- to the constructors generated when we replay the inductives.
        | .ctorInfo info =>
          modify fun s => { s with postponedConstructors := s.postponedConstructors.insert info.name }
        -- Similarly we postpone checking recursors.
        | .recInfo info =>
          modify fun s => { s with postponedRecursors := s.postponedRecursors.insert info.name }
        | .quotInfo _ =>
          -- `Quot.lift` and `Quot.ind` have types that reference `Eq`,
          -- so we need to ensure `Eq` is replayed before adding the quotient declaration.
          replayConstant `Eq
          addDecl (Declaration.quotDecl)
        modify fun s => { s with pending := s.pending.erase name }
      catch ex =>
        throw <| .userError s!"while replaying declaration '{name}':\n{ex}"

/-- Replay a set of constants one at a time. -/
partial def replayConstants (names : NameSet) : M Unit := do
  for n in names do replayConstant n

end

/--
Check that all postponed constructors are identical to those generated
when we replayed the inductives.
-/
def checkPostponedConstructors : M Unit := do
  for ctor in (← get).postponedConstructors do
    match (← get).env.find? ctor, (← read).newConstants[ctor]? with
    | some (.ctorInfo info), some (.ctorInfo info') =>
      if ! (info == info') then throw <| IO.userError s!"Invalid constructor {ctor}"
    | _, _ => throw <| IO.userError s!"No such constructor {ctor}"

/--
Check that all postponed recursors are identical to those generated
when we replayed the inductives.
-/
def checkPostponedRecursors : M Unit := do
  for ctor in (← get).postponedRecursors do
    match (← get).env.find? ctor, (← read).newConstants[ctor]? with
    | some (.recInfo info), some (.recInfo info') =>
      if ! (info == info') then throw <| IO.userError s!"Invalid recursor {ctor}"
    | _, _ => throw <| IO.userError s!"No such recursor {ctor}"

end Replay

open Replay

/--
"Replay" some constants into a `Kernel.Environment`, sending them to the kernel for checking.

Throws a `IO.userError` if the kernel rejects a constant,
or if there are malformed recursors or constructors for inductive types.
-/
def replay (newConstants : Std.HashMap Name ConstantInfo) (env : Kernel.Environment)
    (modules : Std.HashMap Name Name) (selected : Name → Name → Bool) (out : IO.FS.Handle) :
    IO Kernel.Environment := do
  let mut remaining : NameSet := ∅
  for (n, ci) in newConstants.toList do
    -- We skip unsafe constants, and also partial constants.
    -- Later we may want to handle partial constants.
    if !ci.isUnsafe && !ci.isPartial then
      remaining := remaining.insert n
  let (_, s) ← StateRefT'.run (s := { env, remaining }) do
    ReaderT.run (r := { newConstants, modules, selected, out }) do
      for n in remaining do
        replayConstant n
      checkPostponedConstructors
      checkPostponedRecursors
  return s.env

end CheckProfile


private def isToolchain (moduleName : Name) : Bool :=
  ["Init", "Std", "Lean", "Lake", "LeanChecker"].any fun s => s.toName.isPrefixOf moduleName

unsafe def main (args : List String) : IO UInt32 := do
  let [target, mode, output] := args | throw <| IO.userError "expected TARGET MODE OUTPUT.tsv"
  initSearchPath (← findSysroot)
  let out ← IO.FS.Handle.mk output .write
  out.putStrLn s!"import_begin\t{← IO.monoNanosNow}"
  out.flush
  IO.sleep 1000
  let imports ← if target.startsWith "@" then do
    let lines ← IO.FS.lines (target.drop 1).toString
    pure <| lines.filter (fun s => !s.isEmpty && !s.startsWith "#") |>.map fun s =>
      ({ module := s.toName } : Import)
    else pure #[{ module := target.toName }]
  Lean.withImportModules imports {} fun env => do
    out.putStrLn s!"import_end\t{← IO.monoNanosNow}"
    out.flush
    let inventory ← IO.FS.Handle.mk (output ++ ".modules.tsv") .write
    let mut modules : Std.HashMap Name Name := {}
    for (n, _) in env.constants.map₁.toList do
      let m := match env.getModuleIdxFor? n with
        | some idx => env.header.moduleNames[idx.toNat]!
        | none => .anonymous
      modules := modules.insert n m
    for m in env.header.moduleNames do
      let p ← findOLean m
      inventory.putStrLn s!"{m}\t{p}"
    inventory.flush
    -- Ensure the external RSS sampler observes the imported-only plateau.
    IO.sleep 1000
    if mode == "import" then return
    if mode == "deps" then
      let dependencies ← IO.FS.Handle.mk (output ++ ".deps.tsv") .write
      for (n, ci) in env.constants.map₁.toList do
        let m := modules[n]?.getD .anonymous
        if !isToolchain m then
          let mut refs : List String := []
          for ref in ci.getUsedConstantsAsSet do refs := ref.toString :: refs
          dependencies.putStrLn <| "\t".intercalate
            ([n.toString,m.toString,if ci.isUnsafe || ci.isPartial then "skip" else "safe"] ++ refs)
      dependencies.flush
      return
    let selection ← if mode.startsWith "select:" then
      IO.FS.lines (mode.drop 7).toString
      else pure #[]
    let mut selectedModules : NameSet := {}
    let mut selectedDecls : Std.HashMap String Unit := {}
    let mut selectedPrefixes : Array Name := #[]
    for line in selection do
      if line.startsWith "module " then selectedModules := selectedModules.insert (line.drop 7).toString.toName
      else if line.startsWith "decl " then selectedDecls := selectedDecls.insert (line.drop 5).toString ()
      else if line.startsWith "prefix " then selectedPrefixes := selectedPrefixes.push (line.drop 7).toString.toName
    let selected := fun m n =>
      if mode == "fresh" then true
      else if mode == "toolchain" then isToolchain m
      else if mode == "project" then !isToolchain m
      else if mode.startsWith "module:" then m == (mode.drop 7).toString.toName
      else if mode.startsWith "prefix:" then (mode.drop 7).toString.toName.isPrefixOf m
      else if mode.startsWith "select:" then selectedModules.contains m || selectedDecls.contains n.toString ||
        selectedPrefixes.any (·.isPrefixOf m)
      else false
    if !(mode == "fresh" || mode == "toolchain" || mode == "project" ||
         mode.startsWith "module:" || mode.startsWith "prefix:" || mode.startsWith "select:") then
      throw <| IO.userError s!"unknown mode {mode}"
    out.putStrLn s!"replay_begin\t{← IO.monoNanosNow}"
    out.flush
    discard <| CheckProfile.replay env.constants.map₁ (← mkEmptyEnvironment).toKernelEnv modules selected out
    out.putStrLn s!"replay_end\t{← IO.monoNanosNow}"
    out.flush
  return 0
