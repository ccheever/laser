import Lean

/- This pass only parses with Lean's trusted syntax tables. It never imports
ShallowProgram or elaborates a sidecar command. -/
open Lean

partial def checkTree (stx : Syntax) : IO Unit := do
  let k := stx.getKind
  if k == ``Parser.Command.declModifiers then
    -- Doc comments are inert; all attributes and execution/visibility modifiers
    -- stay outside this experimental specification language.
    for arg in stx.getArgs |>.toList.drop 1 do
      unless arg.getArgs.isEmpty do
        throw (IO.userError "unsupported sidecar declaration modifier or attribute")
  if k == ``Parser.Command.declId then
    let n := stx[0].getId
    if n == `obligation || (`obligation).isPrefixOf n || (`_root_.obligation).isPrefixOf n then
      throw (IO.userError "sidecar declaration uses reserved obligation namespace")
  if k == ``Parser.Term.byTactic || k == ``Parser.Term.sorry ||
      k == ``Parser.Command.deriving || k == ``Parser.Command.derivingClasses then
    throw (IO.userError "unsupported sidecar proof term or deriving clause")
  for arg in stx.getArgs do checkTree arg

unsafe def main (args : List String) : IO Unit := do
  let [file] := args | throw (IO.userError "expected sidecar file")
  enableInitializersExecution
  initSearchPath (← findSysroot)
  let env ← importModules #[{ module := `Lean }] {} (loadExts := true)
  let stx ← Parser.testParseFile env file
  let imports := stx[0][2].getArgs
  unless stx[0][0].getArgs.isEmpty && stx[0][1].getArgs.isEmpty &&
      imports.size == 1 && imports[0]![4].getId == `ShallowProgram do
    throw (IO.userError "expected only import ShallowProgram")
  for command in stx[1].getArgs do
    if command.getKind == ``Parser.Command.eoi then continue
    if command.getKind == ``Parser.Command.open then
      checkTree command
    else if command.getKind == ``Parser.Command.declaration &&
        [``Parser.Command.definition, ``Parser.Command.abbrev,
         ``Parser.Command.structure, ``Parser.Command.inductive].contains command[1].getKind then
      checkTree command
      if command[1].getKind == ``Parser.Command.structure &&
          command[1][0].getKind != ``Parser.Command.structureTk then
        throw (IO.userError "sidecar classes are unsupported")
    else
      throw (IO.userError s!"unsupported sidecar command {command.getKind}; allowed: def, abbrev, structure, inductive, open")
