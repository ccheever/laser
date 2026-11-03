import Lean.Replay

/-! [observed] Traverse actual stored references, including proof bodies.
-- @ref LLP 0010.002#2-choices — only standard axioms may justify probes.
-/
open Lean

private partial def visit (env : Environment) (n : Name) :
    StateM (NameSet × NameSet) Unit := do
  if (← get).1.contains n then return
  modify fun (seen, axioms) => (seen.insert n, axioms)
  let some ci := env.find? n | return
  if let .axiomInfo _ := ci then
    modify fun (seen, axioms) => (seen, axioms.insert n)
  for dep in ci.getUsedConstantsAsSet do visit env dep

unsafe def main (args : List String) : IO Unit := do
  let target :: names := args | throw <| IO.userError "TARGET NAMES..."
  initSearchPath (← findSysroot)
  Lean.withImportModules #[{module := target.toName}] {} fun env => do
    let (_, (seen, axioms)) := (names.forM (visit env ·.toName)).run ({}, {})
    IO.println s!"CLOSURE_CONSTANTS {seen.size}"
    for n in axioms do
      IO.println s!"AXIOM {n}"
      unless [``propext, ``Classical.choice, ``Quot.sound].contains n do
        throw <| IO.userError s!"nonstandard axiom {n}"
    for (original,replacement) in [
        ("Layout.Dscan.SliceG.block_0043","Diag1k.FinalReps.block_0043"),
        ("Layout.Dscan.SliceG.block_0906","Diag1k.FinalReps.block_0906"),
        ("SDscan.Split.Quote.source_checked_7","Diag1k.SourceReuse.source_checked_7")] do
      if let some old := env.find? original.toName then
        if let some new := env.find? replacement.toName then
          unless old.type == new.type do throw <| IO.userError s!"statement differs {replacement}"
          IO.println s!"IDENTICAL_STATEMENT {replacement}"
    for n in seen do
      if n == ``sorryAx || n == `Lean.ofReduceBool then
        throw <| IO.userError s!"forbidden constant {n}"
