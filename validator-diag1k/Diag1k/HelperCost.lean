import Lean.Replay

-- [observed] Charge every reachable new helper, including generated matchers.
open Lean

private partial def visit (env : Environment) (n : Name) : StateM NameSet Unit := do
  if (← get).contains n then return
  modify (·.insert n)
  let some ci := env.find? n | return
  for dep in ci.getUsedConstantsAsSet do visit env dep

unsafe def main (_ : List String) : IO Unit := do
  initSearchPath (← findSysroot)
  Lean.withImportModules #[{module := `Diag1k.FinalReps}] {} fun env => do
    let work : StateM NameSet Unit := do
      visit env `Diag1k.FinalReps.block_0043
      visit env `Diag1k.FinalReps.block_0906
    let (_, seen) := work.run {}
    let kenv := env.toKernelEnv
    let mut total := 0
    for n in seen.toList.mergeSort (fun a b => a.toString ≤ b.toString) do
      unless n.toString.startsWith "Diag1k.FrozenForms." ||
          n.toString.startsWith "Diag1k.Parameterized." do continue
      let some ci := env.find? n | continue
      let copyName := Name.str `Diag1k.helper n.toString
      let d ← match ci with
        | .thmInfo v => pure <| Declaration.thmDecl {v with name := copyName}
        | .defnInfo v => pure <| Declaration.defnDecl {v with name := copyName}
        | _ => throw <| IO.userError s!"unexpected helper kind {n}"
      let begin ← IO.monoNanosNow
      match kenv.addDeclCore 0 0 d none with
      | .ok _ =>
        let elapsed := (← IO.monoNanosNow)-begin
        total := total+elapsed
        IO.println s!"HELPER\t{n}\t{elapsed}"
      | .error ex => throw <| IO.userError (← ex.toMessageData {} |>.toString)
    IO.println s!"RESULT\tall-reachable-helpers\t{total}"
