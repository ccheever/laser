import Validator.Lower.FragmentV1Alloc.Literal
import Validator.Lower.FragmentV1Alloc.MetadataLiteral
import Validator.S3.Axioms
import Validator.S3.KernelReplay

/-!
[inferred] The consumer invokes this executable: its imports require the
literal proofs and failing S3 audit, then it replays the kernel and records the
entire local source tree. The checked-in JSON alone is not build evidence.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind kernel checks to consumed words and all proof inputs.
-/
namespace Validator.S3.LiteralReceipt
open Lean

-- Capture this module too. An old executable may never bless modified inputs.
private def compiledHashes : String := audited_hashes%
private def processOptions : Options := Options.empty.set Audit.kernelCheckOption kernel_options%
private def words : String := "showcase/lexer/arm-d/image/lexer-image.words"

private def contents : IO Json := do
  let files ← Audit.sourceFiles Audit.sourceRoots
  let hashes ← Audit.sourceHashes (files ++ Audit.buildConfiguration ++ #[words])
  return Json.mkObj [("format", toJson "laser-literal-receipt-v2"),
    ("sourceRoots", toJson Audit.sourceRoots), ("sha256", hashes)]

def write : IO Unit := do
  let cwd ← IO.FS.realPath (← IO.currentDir)
  unless cwd == Audit.repositoryRoot / "validator" do
    throw (IO.userError "run literal-receipt from the validator directory of its compiled repository")
  Audit.checkKernelOptions processOptions
  Audit.checkCompiledSources Audit.checkedSourceHashes
  Audit.checkCompiledSources compiledHashes
  let checked ← Audit.checkKernelSources Audit.sourceRoots
  let before ← contents
  Audit.replayKernel
  Audit.checkCompiledSources compiledHashes
  let receipt ← contents
  unless before == receipt do throw (IO.userError "audited inputs changed during kernel replay")
  let destination := Audit.repositoryRoot / "showcase/lexer/arm-d/image/literal-receipt.json"
  -- A stable receipt keeps Cargo's cached build stable too.
  let text := receipt.compress ++ "\n"
  if !(← destination.pathExists) || (← IO.FS.readFile destination) != text then
    IO.FS.writeFile destination text
  IO.println s!"literal receipt current: {destination}; {checked} Lean sources and build configuration checked"

end Validator.S3.LiteralReceipt

def main (args : List String) : IO Unit := do
  unless args.isEmpty do throw (IO.userError "usage: lake exe literal-receipt (no arguments)")
  Validator.S3.LiteralReceipt.write
