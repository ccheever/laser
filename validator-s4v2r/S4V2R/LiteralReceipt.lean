import S4V2R.KernelReplay

/-!
[inferred] ShapeRewrite exports a global main, so the native receipt driver
keeps proof imports in the separately built audit target. It requires that target
before replay and compares all six source roots against its compiled snapshot.
An old executable cannot bless an edited, added or deleted source.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind each conditional image to current audited sources and bounded kernel replay.
-/
namespace S4V2R.LiteralReceipt
open Lean

private def processOptions : Options := Options.empty.set Audit.kernelCheckOption v2r_kernel_options%

private def contents (selection : String) : IO Json := do
  let files ← Audit.sourceFiles Audit.receiptRoots
  let words := s!"showcase/lexer/arm-d/image/{selection}/lexer-image.words"
  let hashes ← Audit.sourceHashes (files ++ Audit.buildConfiguration ++ #[words])
  return Json.mkObj [("format", toJson s!"laser-{selection}-literal-receipt-v1"),
    ("sourceRoots", toJson Audit.receiptRoots), ("sha256", hashes)]

def write (selection : String) (variant : Name) (compiledHashes : String) (args : List String) : IO Unit := do
  unless args.isEmpty do throw (IO.userError s!"usage: lake exe {selection}-receipt (no arguments)")
  let cwd ← IO.FS.realPath (← IO.currentDir)
  unless cwd == Audit.repositoryRoot / "validator-s4v2r" do
    throw (IO.userError "run the receipt from validator-s4v2r in its compiled repository")
  Audit.checkKernelOptions processOptions
  Audit.checkCompiledSources compiledHashes Audit.receiptRoots
  let checked ← Audit.checkKernelSources Audit.receiptRoots
  let before ← contents selection
  let audit ← IO.Process.output {
    cmd := "lake"
    args := #["build", "S4V2R.Axioms"]
    cwd := some cwd
    env := #[("LEAN_NUM_THREADS", some "1")] }
  unless audit.exitCode == 0 do
    throw (IO.userError s!"conditional image audit failed:\n{audit.stdout}{audit.stderr}")
  IO.print audit.stdout
  IO.print audit.stderr
  Audit.replayKernel variant
  Audit.checkCompiledSources compiledHashes Audit.receiptRoots
  let receipt ← contents selection
  unless before == receipt do throw (IO.userError "audited inputs changed during gate/replay")
  let destination := Audit.repositoryRoot / s!"showcase/lexer/arm-d/image/{selection}/literal-receipt.json"
  let text := receipt.compress ++ "\n"
  let previous ← if ← destination.pathExists then IO.FS.readFile destination else pure ""
  if previous != text then IO.FS.writeFile destination text
  IO.println s!"conditional literal receipt current: {destination}; {checked} Lean sources checked"

end S4V2R.LiteralReceipt
