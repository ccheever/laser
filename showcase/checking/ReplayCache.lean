/-
Usage: the guarded Python driver `python3 showcase/checking/replay-cache --help`.
From a built package: lake env lean --run ../showcase/checking/ReplayCache.lean
  TARGET RUN_DIRECTORY WORKERS MODE OFFSET
Every invocation MUST use lean-guard.py and LAKE_JOBS=1. Only shared checking
uses LEAN_NUM_THREADS=N; the child launcher sets it after the guard.
The first process writes manifest.json, then accepts ["export", requests] once.
Requests: ["task", [dependency member arrays...], [miss members...]], or ["quit"].
Shared mode runs N dedicated IO tasks sharing the immutable imported environment.
The driver sends install ONLY for authenticated hits or acceptances in this run.
No cache is read or written here. Only successful checked responses authorize
cache writes. Kernel environments start empty, never from the imported env.
Adapted from Lean.Replay (Apache 2.0, Kim Morrison); see LICENSE-Lean-Replay.txt.
-/
import Lean.Replay
import Lean.Compiler.ImplementedByAttr
import Lean.Compiler.ExternAttr
open Lean

-- @ref LLP 0010.002#2-choices — replay into an empty environment, with audited dependencies.
namespace ReplayCache

def arr (xs : List Json) : Json := .arr xs.toArray
def str (s : String) : Json := .str s
def num (n : Nat) : Json := toJson n

def nameParts : Name → List Json
  | .anonymous => []
  | .str p s => nameParts p ++ [arr [str "s", str s]]
  | .num p n => nameParts p ++ [arr [str "n", num n]]
def nj (n : Name) : Json := arr (nameParts n)
def names (ns : List Name) : Json := arr (ns.map nj)

def lj : Level → Json
  | .zero => arr [str "zero"]
  | .succ u => arr [str "succ", lj u]
  | .max u v => arr [str "max", lj u, lj v]
  | .imax u v => arr [str "imax", lj u, lj v]
  | .param n => arr [str "param", nj n]
  | .mvar n => arr [str "mvar", nj n.name]

structure ExportState where
  ids : Std.HashMap ExprStructEq Nat := {}
  next : Nat := 0
abbrev E := StateRefT ExportState IO

def ref (n : Nat) : Json := arr [str "ref", num n]

-- Expr.hash selects buckets, with structural equality; it is never a key.
-- Python computes SHA-256 after replacing child IDs by their SHA-256 digests.
partial def ej (out : IO.FS.Handle) (e : Expr) : E Json := do
  if let .mdata _ body := e then return ← ej out body
  if let some id := (← get).ids[ExprStructEq.mk e]? then return ref id
  let fields ← match e with
    | .bvar n => pure [str "bvar", num n]
    | .fvar n => pure [str "fvar", nj n.name]
    | .mvar n => pure [str "mvar", nj n.name]
    | .sort u => pure [str "sort", lj u]
    | .const n us => pure [str "const", nj n, arr (us.map lj)]
    | .app f a => pure [str "app", ← ej out f, ← ej out a]
    | .lam _ t b _ => pure [str "lam", ← ej out t, ← ej out b]
    | .forallE _ t b _ => pure [str "forall", ← ej out t, ← ej out b]
    | .letE _ t v b _ => pure [str "let", ← ej out t, ← ej out v, ← ej out b]
    | .lit (.natVal n) => pure [str "nat", str (toString n)]
    | .lit (.strVal s) => pure [str "string", str s]
    | .proj n i v => pure [str "proj", nj n, num i, ← ej out v]
    | .mdata .. => unreachable!
  let id := (← get).next
  modify fun s => { ids := s.ids.insert (ExprStructEq.mk e) id, next := id + 1 }
  out.putStrLn (arr ([str "expr", num id] ++ fields)).compress
  return ref id

def kind : ConstantInfo → String
  | .axiomInfo _ => "axiom"
  | .defnInfo _ => "def"
  | .thmInfo _ => "theorem"
  | .opaqueInfo _ => "opaque"
  | .inductInfo _ => "inductive"
  | .ctorInfo _ => "constructor"
  | .recInfo _ => "recursor"
  | .quotInfo _ => "quotient"

def cj (out : IO.FS.Handle) (ci : ConstantInfo) : E Json := do
  let base := [str (kind ci), nj ci.name, names ci.levelParams, ← ej out ci.type]
  let extra ← match ci with
    | .axiomInfo v => pure [toJson v.isUnsafe]
    | .defnInfo v => pure [← ej out v.value, (match v.hints with | .opaque => arr [str "opaque"] | .abbrev => arr [str "abbrev"] | .regular h => arr [str "regular", num h.toNat]), str (reprStr v.safety)]
    | .thmInfo v => pure [← ej out v.value]
    | .opaqueInfo v => pure [← ej out v.value, toJson v.isUnsafe]
    | .inductInfo v => pure [num v.numParams, num v.numIndices, names v.all, names v.ctors,
        num v.numNested, toJson v.isRec, toJson v.isUnsafe, toJson v.isReflexive]
    | .ctorInfo v => pure [nj v.induct, num v.cidx, num v.numParams, num v.numFields, toJson v.isUnsafe]
    | .recInfo v => do
      let rules ← v.rules.mapM fun r => do pure <| arr [nj r.ctor, num r.nfields, ← ej out r.rhs]
      pure [names v.all, num v.numParams, num v.numIndices, num v.numMotives, num v.numMinors,
        arr rules, toJson v.k, toJson v.isUnsafe]
    | .quotInfo v => pure [str (match v.kind with | .type => "type" | .ctor => "ctor" | .lift => "lift" | .ind => "ind")]
  return arr (base ++ extra)

def family (ci : ConstantInfo) : List Name :=
  match ci with
  | .inductInfo v => v.all
  | .ctorInfo v => [v.induct]
  | .recInfo v => v.all
  | .quotInfo _ => [`Quot, `Quot.mk, `Quot.lift, `Quot.ind]
  | _ => []

def used (ci : ConstantInfo) : NameSet := Id.run do
  let mut ns := ci.getUsedConstantsAsSet
  if let .recInfo v := ci then
    for r in v.rules do
      ns := ns.insert r.ctor
      for n in r.rhs.getUsedConstantsAsSet do ns := ns.insert n
  if let .inductInfo v := ci then
    for n in v.ctors do ns := ns.insert n
  if let .ctorInfo v := ci then ns := ns.insert v.induct
  if let .quotInfo _ := ci then ns := ns.insert `Eq
  return ns

unsafe def exportPart (env : Environment) (_moduleName : String) (paths : Array String)
    (part : Nat) (path : String) : IO Unit := do
  let data ← readModuleDataParts (paths.map System.FilePath.mk)
  let some selected := data[part]? | throw <| IO.userError "missing module part"
  let out ← IO.FS.Handle.mk path .write
  discard <| (do
    for ci in selected.1.constants do
      let n := ci.name
      let module := match env.getModuleIdxFor? n with
        | some i => env.header.moduleNames[i.toNat]!
        | none => .anonymous
      let descriptor ← cj out ci
      let deps := (used ci).toArray.qsort Name.lt
      out.putStrLn (arr [str "constant", str n.toString, str module.toString,
        descriptor, toJson (deps.map Name.toString), toJson ((family ci).map Name.toString),
        toJson (ci.isUnsafe || ci.isPartial), toJson (none : Option String), toJson false]).compress
    out.putStrLn (arr [str "complete", str Lean.versionString]).compress
    out.flush : E Unit).run' {}
  -- Retain these regions until process exit; no live Expr is freed underneath
  -- serialization. readModuleDataParts relocates objects shared by prefix parts.
  pure ()

unsafe def providers (env : Environment) : IO (Std.HashMap Name Nat) := do
  let mut result := {}
  for i in [:env.header.moduleData.size] do
    for ci in env.header.moduleData[i]!.constants do
      if ptrEq ci (env.constants.map₁[ci.name]!) then result := result.insert ci.name i
  unless result.size == env.constants.map₁.size do
    throw <| IO.userError "could not bind every imported constant to its physical module snapshot"
  return result

unsafe def manifest (env : Environment) (directory : String) (importNs : Nat) : IO Unit := do
  let chosen ← providers env
  let mut modules : Array Json := #[]
  for i in [:env.header.moduleNames.size] do
    let n := env.header.moduleNames[i]!
    let main ← findOLean n
    let mut paths := #[main.toString]
    if env.header.moduleData[i]!.isModule then
      paths := paths.push (main.toString ++ ".server") |>.push (main.toString ++ ".private")
    let keep := env.header.moduleData[i]!.constNames.filter fun name => chosen[name]? == some i
    modules := modules.push (arr [str n.toString, toJson paths, .arr (keep.map fun name => arr [str name.toString, str (match env.getModuleIdxFor? name with
      | some idx => env.header.moduleNames[idx.toNat]!.toString
      | none => "[anonymous]")])])
  -- Attributes can be attached in later modules. Read them from this run's full
  -- imported environment, never from a defining module's memo.
  let flagsBegin ← IO.monoNanosNow
  let mut flags : Array Json := #[]
  for (n, _) in env.constants.map₁.toList do
    let impl := Compiler.getImplementedBy? env n |>.map Name.toString
    let ext := isExtern env n
    if impl.isSome || ext then flags := flags.push (arr [str n.toString, toJson impl, toJson ext])
  IO.FS.writeFile (directory ++ "/manifest.json") (arr [str Lean.versionString,
    str (← IO.appPath).toString, num importNs, .arr modules, .arr flags, num ((← IO.monoNanosNow)-flagsBegin)]).compress

def declaration (env : Environment) (members : Array Name) : IO Declaration := do
  let infos := members.map fun n => env.constants.map₁[n]!
  if infos.any (fun ci => match ci with | .quotInfo _ => true | _ => false) then return .quotDecl
  if let some ci := infos.find? (fun ci => match ci with | .inductInfo _ => true | _ => false) then
    let v := ci.inductiveVal!
    let types := v.all.map fun n =>
      let c := env.constants.map₁[n]!
      { name := c.name, type := c.type, ctors := c.inductiveVal!.ctors.map fun k =>
          let ctor := env.constants.map₁[k]!
          { name := ctor.name, type := ctor.type } : InductiveType }
    return .inductDecl v.levelParams v.numParams types v.isUnsafe
  if infos.size != 1 then throw <| IO.userError "invalid declaration unit"
  match infos[0]! with
  | .axiomInfo v => return .axiomDecl v
  | .defnInfo v => return .defnDecl v
  | .thmInfo v => return .thmDecl v
  | .opaqueInfo v => return .opaqueDecl v
  | _ => throw <| IO.userError "orphan generated declaration"

def validateGenerated (source : Environment) (env : Kernel.Environment) (members : Array Name) : IO Unit := do
  for n in members do
    match source.constants.map₁[n]!, env.find? n with
    | .ctorInfo a, some (.ctorInfo b) =>
      unless a == b do throw <| IO.userError s!"invalid constructor {n}"
    | .recInfo a, some (.recInfo b) =>
      unless a == b do throw <| IO.userError s!"invalid recursor {n}"
    | .inductInfo a, some (.inductInfo b) =>
      unless a.name == b.name && a.type == b.type && a.levelParams == b.levelParams &&
        a.all == b.all && a.ctors == b.ctors && a.numParams == b.numParams &&
        a.numIndices == b.numIndices && a.numNested == b.numNested && a.isRec == b.isRec &&
        a.isUnsafe == b.isUnsafe && a.isReflexive == b.isReflexive do
        throw <| IO.userError s!"invalid inductive {n}"
    | .quotInfo a, some (.quotInfo b) =>
      let sameKind := match a.kind, b.kind with
        | .type, .type | .ctor, .ctor | .lift, .lift | .ind, .ind => true
        | _, _ => false
      unless sameKind && a.name == b.name && a.type == b.type && a.levelParams == b.levelParams do
        throw <| IO.userError s!"invalid quotient {n}"
    | .ctorInfo _, _ | .recInfo _, _ | .inductInfo _, _ | .quotInfo _, _ =>
      throw <| IO.userError s!"missing generated declaration {n}"
    | _, _ => pure ()

def applyUnit (source : Environment) (index : Std.HashMap String Name)
    (env : Kernel.Environment) (members : Json) (checked : Bool) : IO (Kernel.Environment × Nat) := do
  let ns ← (← IO.ofExcept members.getArr?).mapM fun j => do
    let s ← IO.ofExcept j.getStr?
    let some n := index[s]? | throw <| IO.userError s!"unknown constant {s}"
    pure n
  let d ← declaration source ns
  let begin ← IO.monoNanosNow
  let result := if checked then env.addDeclCore 0 0 d none else env.addDeclWithoutChecking d
  match result with
  | .ok next =>
    let finish ← IO.monoNanosNow
    validateGenerated source next ns
    return (next, finish-begin)
  | .error ex => throw <| IO.userError (← ex.toMessageData {} |>.toString)

unsafe def serve (source : Environment) (index : Std.HashMap String Name)
    (request response : String) (shared leader : Bool) (_directory : String) : IO Unit := do
  let input ← IO.FS.Handle.mk request .read
  let out ← IO.FS.Handle.mk response .write
  let mut env := (← mkEmptyEnvironment).toKernelEnv
  out.putStrLn (arr [str "ready", str Lean.versionString, str (← IO.appPath).toString]).compress
  out.flush
  repeat
    let line ← input.getLine
    if line.isEmpty then break
    let req ← IO.ofExcept (Json.parse line)
    let xs ← IO.ofExcept req.getArr?
    let op ← IO.ofExcept xs[0]!.getStr?
    if op == "quit" then break
    try
      if op == "export" && leader then
        let begin ← IO.monoNanosNow
        for job in (← IO.ofExcept xs[1]!.getArr?) do
          let pair ← IO.ofExcept job.getArr?
          let paths ← (← IO.ofExcept pair[1]!.getArr?).mapM fun j => IO.ofExcept j.getStr?
          exportPart source (← IO.ofExcept pair[0]!.getStr?) paths
            (← IO.ofExcept pair[2]!.getNat?) (← IO.ofExcept pair[3]!.getStr?)
        out.putStrLn (arr [str "exported", num ((← IO.monoNanosNow)-begin)]).compress
        out.flush
        continue
      if shared then env := (← mkEmptyEnvironment).toKernelEnv
      unless op == "task" do throw <| IO.userError "unknown request"
      let installs ← IO.ofExcept xs[1]!.getArr?
      for members in installs do
        env := (← applyUnit source index env members false).1
      let (next, ns) ← applyUnit source index env xs[2]! true
      env := next
      out.putStrLn (arr [str "accepted", num ns]).compress
    catch e => out.putStrLn (arr [str "error", str e.toString]).compress
    out.flush
end ReplayCache

unsafe def main (args : List String) : IO UInt32 := do
  let [target, directory, count, mode, offset] := args
    | throw <| IO.userError "expected TARGET DIRECTORY WORKERS MODE OFFSET"
  initSearchPath (← findSysroot)
  let begin ← IO.monoNanosNow
  Lean.withImportModules #[{module := target.toName}] {} fun env => do
    let importNs := (← IO.monoNanosNow)-begin
    if offset == "0" then ReplayCache.manifest env directory importNs
    let mut index : Std.HashMap String Name := {}
    for (n, _) in env.constants.map₁.toList do
      if index.contains n.toString then throw <| IO.userError "ambiguous printed name"
      index := index.insert n.toString n
    let mut tasks := #[]
    for i in [:count.toNat!] do
      let n := i + offset.toNat!
      let request := directory ++ s!"/w{n}.in"
      let response := directory ++ s!"/w{n}.out"
      if mode == "shared" then
        tasks := tasks.push (← IO.asTask (ReplayCache.serve env index request response true (n == 0) directory) .dedicated)
      else ReplayCache.serve env index request response false (n == 0) directory
    for task in tasks do
      match task.get with
      | .ok _ => pure ()
      | .error e => throw e
  return 0
