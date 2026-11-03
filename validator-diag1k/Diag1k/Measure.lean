import Lean.Replay

/-! [observed] One imported proposition or stored declaration per process.
The timed region is exactly Kernel.Environment.addDeclCore. Imported
dependencies are trusted here, as in PROFILE's selection-only controls.
-- @ref LLP 0010.002#2-choices — diagnose conversion without changing statements.
-/
open Lean

unsafe def main (args : List String) : IO UInt32 := do
  let [target, mode, name] := args | throw <| IO.userError "TARGET prop|copy NAME"
  initSearchPath (← findSysroot)
  Lean.withImportModules #[{ module := target.toName }] {} fun env => do
    let n := name.toName
    let d ← if mode == "prop" then do
      let p := mkConst n
      let dec := mkConst (name ++ "_dec").toName
      let refl := mkApp2 (mkConst ``Eq.refl [Level.succ Level.zero])
        (mkConst ``Bool) (mkConst ``Bool.true)
      pure <| Declaration.thmDecl {
        name := `Diag1k.measured, levelParams := [], type := p,
        value := mkApp3 (mkConst ``of_decide_eq_true) p dec refl }
    else do
      let some ci := env.find? n | throw <| IO.userError s!"unknown {n}"
      match ci with
      | .thmInfo v => pure <| Declaration.thmDecl { v with name := `Diag1k.measured }
      | .defnInfo v => pure <| Declaration.defnDecl { v with name := `Diag1k.measured }
      | _ => throw <| IO.userError "expected theorem or definition"
    let kenv := env.toKernelEnv
    let begin ← IO.monoNanosNow
    match kenv.addDeclCore 0 0 d none with
    | .ok _ =>
      let elapsed := (← IO.monoNanosNow) - begin
      IO.println s!"RESULT\t{name}\t{elapsed}"
    | .error ex => throw <| IO.userError (← ex.toMessageData {} |>.toString)
  return 0
