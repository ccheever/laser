import Validator.Lower.FragmentV1Alloc.Compiler

/-!+[observed] Executable lowering diagnostics over all frozen declarations.
-- @ref LLP 0002.003#34-producers — compile every declaration, including predicates.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

set_option maxRecDepth 8192

def loweringDiagnostics : IO Unit := do
  let candidate := plan lexerS3
  IO.println s!"frameBytes={frameBytes candidate}; functions={candidate.frames.length}"
  match check lexerS3 candidate with
  | .error e => throw (IO.userError s!"checker rejected planner: {repr e}")
  | .ok () => IO.println "allocation accepted"
  for fn in lexerS3.functions do
    match (lowerFunction lexerS3 candidate fn).run {} with
    | .error e => throw (IO.userError s!"{fn.name}: {repr e}")
    | .ok (_, state) =>
      IO.println s!"{fn.name}: {state.items.length} symbolic items, {state.nodes.length} nodes"

#eval loweringDiagnostics

def compilationDiagnostics : IO Unit := do
  match compiler.compile lexerS3 with
  | .error e => throw (IO.userError s!"compilation failed: {repr e}")
  | .ok image =>
    IO.println s!"image: {image.words.length} words; {image.codeWords} code words; {image.nodes.length} nodes; {image.calls.length} calls"

#eval compilationDiagnostics

end Validator.Lower.FragmentV1Alloc
