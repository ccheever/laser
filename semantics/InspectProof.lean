import Lean

/- Trusted compiled-module inspection, never concatenated with a sidecar.
Extension loading stays disabled so sidecar elaboration and logging cannot run. -/
open Lean

-- Traverse actual kernel declarations, without sidecar-controlled printers or
-- cached reports. The visited set handles inductive/recursor cycles.
partial def dependencies (env : Environment) (name : Name) :
    StateM (NameSet × NameSet) Unit := do
  let (seen, axioms) ← get
  if seen.contains name then return
  set (seen.insert name, axioms)
  let some info := env.checked.get.find? name | panic! "missing proof dependency"
  if info matches .axiomInfo _ then modify fun (seen, axs) => (seen, axs.insert name)
  let mut terms := #[info.type]
  match info with
  | .defnInfo v => terms := terms.push v.value
  | .thmInfo v => terms := terms.push v.value
  | .opaqueInfo v => terms := terms.push v.value
  | .inductInfo v => for ctor in v.ctors do dependencies env ctor
  | _ => pure ()
  for term in terms do
    for dep in term.getUsedConstants do dependencies env dep

def main (args : List String) : IO Unit := do
  let [moduleName] := args | throw (IO.userError "expected compiled proof module")
  initSearchPath (← findSysroot)
  let env ← importModules #[{ module := Name.mkSimple moduleName }] {} (loadExts := false)
  let .some (.thmInfo thm) := env.find? `obligation
    | throw (IO.userError "missing theorem obligation")
  let .some (.defnInfo goal) := env.find? `goal
    | throw (IO.userError "missing definition goal")
  unless goal.type == .sort .zero do throw (IO.userError "goal is not a proposition")
  unless thm.type == mkConst `goal do
    throw (IO.userError "obligation does not state the designated declaration goal")
  let deps := ((dependencies env `obligation).run (∅, ∅)).2.2.toArray
  let baseline ← importModules #[{ module := `ShallowProgram }] {} (loadExts := false)
  let declarations := env.constants.fold (init := #[]) fun names name _ =>
    if (baseline.find? name).isNone && name != `obligation &&
        !name.toString.startsWith "obligation." then names.push name.toString else names
  IO.println <| Json.compress <| Json.mkObj [
    ("axioms", toJson (deps.map Name.toString)),
    ("declarations", toJson declarations)]
