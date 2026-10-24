import Lean
import Lean.Replay

/- Trusted compiled-module inspection, never concatenated with a sidecar.
Extension loading stays disabled; imported declarations are replayed through
 the kernel before inspecting their dependencies. -/
open Lean

partial def dependencies (env : Kernel.Environment) (name : Name) :
    StateT (NameSet × NameSet) IO Unit := do
  let (seen, axioms) ← get
  if seen.contains name then return
  set (seen.insert name, axioms)
  let some info := env.find? name
    | throw (IO.userError s!"missing proof dependency {name}")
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

partial def natList (e : Expr) : IO (List Nat) := do
  if e.isAppOfArity ``List.nil 1 then return []
  if e.isAppOfArity ``List.cons 3 then
    let numeral := e.getArg! 1
    let numeral := if numeral.isAppOfArity ``OfNat.ofNat 3 then numeral.getArg! 1 else numeral
    let some n := numeral.rawNatLit? | throw (IO.userError "invalid deep function id")
    return n :: (← natList (e.getArg! 2))
  throw (IO.userError "invalid deep function inventory")

def main (args : List String) : IO Unit := do
  let moduleName :: sidecar := args
    | throw (IO.userError "expected compiled proof module and optional specification module")
  unless sidecar.length ≤ 1 do throw (IO.userError "too many module names")
  initSearchPath (← findSysroot)
  let env ← importModules #[{ module := Name.mkSimple moduleName }] {} (loadExts := false)
  let baseline ← importModules #[{ module := `ShallowProgram }] {} (loadExts := false)
  let additions := env.constants.fold (init := ({} : Std.HashMap Name ConstantInfo)) fun cs n ci =>
    if (baseline.find? n).isNone then cs.insert n ci else cs
  for (n, ci) in additions.toList do
    if ci.isUnsafe || ci.isPartial then
      throw (IO.userError s!"cannot kernel-replay unsafe or partial declaration {n}")
  let checked ← baseline.toKernelEnv.replay additions
  let goalOnly := sidecar == ["--goal"]
  if !goalOnly then
    let .some (.thmInfo thm) := checked.find? `obligation
      | throw (IO.userError "missing theorem obligation")
    unless thm.type == mkConst `goal do
      throw (IO.userError "obligation does not state the designated declaration goal")
  let .some (.defnInfo goal) := checked.find? `goal
    | throw (IO.userError "missing definition goal")
  unless goal.type == .sort .zero do throw (IO.userError "goal is not a proposition")
  let (_, (seen, axs)) ← (dependencies checked (if goalOnly then `goal else `obligation)).run (∅, ∅)
  let spec ← match sidecar with
    | [] => pure baseline
    | ["--goal"] => pure env
    | [name] => importModules #[{ module := Name.mkSimple name }] {} (loadExts := false)
    | _ => throw (IO.userError "too many specification modules")
  let declarations := spec.constants.fold (init := #[]) fun names name _ =>
    if (baseline.find? name).isNone then names.push name.toString else names
  -- fnN exists for every translated source function; only program.functions
  -- has deep witnesses. Compare dependency identities, not source spellings.
  let .some (.defnInfo ids) := checked.find? `deepFunctionIds
    | throw (IO.userError "missing deep function inventory")
  let ids ← natList ids.value
  let sourceFunctions := seen.toArray.filterMap fun n =>
    match n.toString.drop 2 |>.toString.toNat? with
    | some id => if n == Name.mkSimple s!"fn{id}" then some id else none
    | none => none
  let unvalidated := seen.toArray.filter fun n =>
    match n.toString.drop 2 |>.toString.toNat? with
    | some id => n == Name.mkSimple s!"fn{id}" && !ids.contains id
    | none => false
  let (proposition, _) ← ((Meta.ppExpr goal.value).run').toIO { fileName := "<audit>", fileMap := default } { env := env }
  IO.println <| Json.compress <| Json.mkObj [
    ("proposition", toJson (toString proposition)),
    ("axioms", toJson (axs.toArray.map Name.toString)),
    ("declarations", toJson declarations),
    ("source_functions", toJson sourceFunctions),
    ("unvalidated_functions", toJson (unvalidated.map Name.toString))]
