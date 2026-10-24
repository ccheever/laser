import Lean
open Lean
-- Read the elaborated proposition even when all proof attempts remain open.
def main (args : List String) : IO Unit := do
  let [moduleName] := args | throw (IO.userError "expected specification module")
  initSearchPath (← findSysroot)
  let env ← importModules #[{ module := Name.mkSimple moduleName }] {} (loadExts := false)
  let some (.defnInfo goal) := env.find? `goal | throw (IO.userError "missing definition goal")
  unless goal.type == .sort .zero do throw (IO.userError "goal is not a proposition")
  let proposition ← ((Meta.ppExpr goal.value).run').toIO { fileName := "<audit>", fileMap := default } { env := env }
  IO.println (toJson (toString proposition.1)).compress
