import S4Homes.Recipe.Literal
import S4Homes.Recipe.MetadataLiteral
import S4Homes.Axioms
import S4Homes.KernelReplay

/-!
[inferred] The consumer invokes this executable: its imports require the
literal proofs and failing S4 audit, then it replays the kernel and records the
entire local source tree. The checked-in JSON alone is not build evidence.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind kernel checks to consumed words and all proof inputs.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.LiteralReceipt
open Lean

-- Capture this module too. An old executable may never bless modified inputs.
private def compiledHashes : String := s4_audited_hashes%
private def processOptions : Options := Options.empty.set Audit.kernelCheckOption s4_kernel_options%
private def words : String := "showcase/lexer/arm-d/image/s4recipe/lexer-image.words"

private def contents : IO Json := do
  let files ← Audit.sourceFiles Audit.sourceRoots
  let hashes ← Audit.sourceHashes (files ++ Audit.buildConfiguration ++ #[words])
  return Json.mkObj [("format", toJson "laser-s4recipe-literal-receipt-v1"),
    ("sourceRoots", toJson Audit.sourceRoots), ("sha256", hashes)]

def write : IO Unit := do
  let cwd ← IO.FS.realPath (← IO.currentDir)
  unless cwd == Audit.repositoryRoot / "validator-s4homes" do
    throw (IO.userError "run s4recipe-receipt from the validator-s4homes directory of its compiled repository")
  Audit.checkKernelOptions processOptions
  Audit.checkCompiledSources Audit.checkedSourceHashes Audit.sourceRoots
  Audit.checkCompiledSources compiledHashes Audit.sourceRoots
  let checked ← Audit.checkKernelSources Audit.sourceRoots
  let before ← contents
  Audit.replayRecipeKernel
  Audit.checkCompiledSources compiledHashes Audit.sourceRoots
  let receipt ← contents
  unless before == receipt do throw (IO.userError "audited inputs changed during kernel replay")
  let destination := Audit.repositoryRoot / "showcase/lexer/arm-d/image/s4recipe/literal-receipt.json"
  -- A stable receipt keeps Cargo's cached build stable too.
  let text := receipt.compress ++ "\n"
  let previous ← if ← destination.pathExists then IO.FS.readFile destination else pure ""
  if previous != text then IO.FS.writeFile destination text
  IO.println s!"literal receipt current: {destination}; {checked} Lean sources and build configuration checked"

end Validator.Lower.FragmentV1.S4Homes.Recipe.LiteralReceipt

def main (args : List String) : IO Unit := do
  unless args.isEmpty do throw (IO.userError "usage: lake exe s4recipe-receipt (no arguments)")
  Validator.Lower.FragmentV1.S4Homes.Recipe.LiteralReceipt.write
