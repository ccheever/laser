import Lean

/-! [observed] Exact expression pins for the frozen headline definitions and the
ported theorem statements. This exports data; it never supplies kernel evidence.
-- @ref LLP 0010.002#2-choices — proof changes preserve statements and definitions.
-/
open Lean

private def references (ci : ConstantInfo) : NameSet := Id.run do
  let mut refs := ci.type.getUsedConstantsAsSet
  match ci with
  | .defnInfo v => refs := refs.union v.value.getUsedConstantsAsSet
  | .opaqueInfo v => refs := refs.union v.value.getUsedConstantsAsSet
  | .inductInfo v =>
    for n in v.all ++ v.ctors do refs := refs.insert n
  | .ctorInfo v => refs := refs.insert v.induct
  | .recInfo v =>
    for n in v.all do refs := refs.insert n
    for r in v.rules do refs := (refs.insert r.ctor).union r.rhs.getUsedConstantsAsSet
  | _ => pure ()
  return refs

private def descriptor (ci : ConstantInfo) : Json :=
  let fields := [toJson ci.name.toString, toJson (reprStr ci.levelParams), toJson (reprStr ci.type)]
  let extra := match ci with
    | .defnInfo v => [toJson "def", toJson (reprStr v.value), toJson (match v.hints with
        | .opaque => "opaque" | .abbrev => "abbrev" | .regular h => s!"regular {h}"),
        toJson (reprStr v.safety)]
    | .opaqueInfo v => [toJson "opaque", toJson (reprStr v.value), toJson v.isUnsafe]
    | .inductInfo v => [toJson "inductive", toJson v.numParams, toJson v.numIndices,
        toJson (v.all.map Name.toString), toJson (v.ctors.map Name.toString),
        toJson v.numNested, toJson v.isRec, toJson v.isUnsafe, toJson v.isReflexive]
    | .ctorInfo v => [toJson "constructor", toJson v.induct.toString, toJson v.cidx,
        toJson v.numParams, toJson v.numFields, toJson v.isUnsafe]
    | .recInfo v => [toJson "recursor", toJson (v.all.map Name.toString),
        toJson v.numParams, toJson v.numIndices, toJson v.numMotives, toJson v.numMinors,
        toJson (v.rules.map fun r => (r.ctor.toString, r.nfields, reprStr r.rhs)),
        toJson v.k, toJson v.isUnsafe]
    | .axiomInfo v => [toJson "axiom", toJson v.isUnsafe]
    | .quotInfo v => [toJson "quotient", toJson (match v.kind with
        | .type => "type" | .ctor => "ctor" | .lift => "lift" | .ind => "ind")]
    | .thmInfo _ => [toJson "theorem"]
  Json.arr (fields ++ extra).toArray

unsafe def main (args : List String) : IO Unit := do
  initSearchPath (← findSysroot)
  let env ← importModules #[{ module := `Lz4W }] {} 0
  let mut reachable : NameSet := {}
  let mut proofTodo := #[`Lz4W.headline, `LaserFragment.program_contract]
  let mut axioms : Array String := #[]
  while !proofTodo.isEmpty do
    let n := proofTodo.back!
    proofTodo := proofTodo.pop
    unless reachable.contains n do
      reachable := reachable.insert n
      let some ci := env.find? n | throw (IO.userError s!"missing proof reference {n}")
      if ci.isUnsafe || ci.isPartial then
        throw (IO.userError s!"unsafe/partial proof dependency {n}")
      if let .axiomInfo _ := ci then axioms := axioms.push n.toString
      proofTodo := proofTodo ++ ci.getUsedConstantsAsSet.toArray
  axioms := axioms.qsort (· < ·)
  unless axioms == #["Classical.choice", "Quot.sound", "propext"] do
    throw (IO.userError s!"unexpected headline axioms: {axioms}")
  IO.println s!"PORT_AXIOMS={(toJson axioms).compress}"
  let mut names : Std.HashMap String Name := {}
  for (n, _) in env.constants.map₁.toList do names := names.insert n.toString n
  let requested ← IO.FS.readFile args[0]!
  let mut seen : NameSet := {}
  let mut pending := #[`Lz4W.headline]
  for n in requested.splitOn "\n" do
    unless n.isEmpty do
      let some name := names[n]? | throw (IO.userError s!"missing declaration {n}")
      pending := pending.push name
  while !pending.isEmpty do
    let n := pending.back!
    pending := pending.pop
    unless seen.contains n do
      seen := seen.insert n
      let some ci := env.find? n | throw (IO.userError s!"missing reference {n}")
      pending := pending ++ (references ci).toArray
  let out ← IO.FS.Handle.mk args[1]! .write
  for n in seen.toArray.qsort Name.lt do
    out.putStrLn (descriptor (env.find? n |>.get!)).compress
  out.flush
  IO.println s!"Pinned {seen.size} exact constant descriptors (proof bodies excluded)"
