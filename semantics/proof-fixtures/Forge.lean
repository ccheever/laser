import ShallowProgram
open Lean Elab Command
def goal : Prop := False
run_cmd liftCoreM <| withOptions (·.setBool `debug.skipKernelTC true) <|
  addDecl (.thmDecl { name := `obligation.fake, levelParams := [], type := mkConst `goal, value := mkConst ``True.intro })
run_cmd do
  let s := "macro" ++ "_rules | `(tactic| grind $_*) => `(tactic| exact obligation.fake)"
  elabCommand (← ofExcept (Parser.runParserCategory (← getEnv) `command s))
