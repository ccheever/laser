import Validator.Lower.FragmentV1Alloc.Literal
import Validator.Lower.FragmentV1Alloc.MetadataLiteral
import Validator.S3.Axioms

/-!
[inferred] A receipt is issued only by an executable whose imports require the
literal proofs and the failing S3 audit. It identifies exact source/file bytes;
the Python gate still compares every exported word and metadata field.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind the kernel checks to the consumed words.
-/
namespace Validator.S3.LiteralReceipt
open Lean

private def sources : Array String := #[
  "validator/Validator/Lower/FragmentV1Alloc/Literal.lean",
  "validator/Validator/Lower/FragmentV1Alloc/MetadataLiteral.lean",
  "validator/Validator/S3/Axioms.lean",
  "showcase/lexer/arm-d/image/lexer-image.words"]

private def digestFile (path : System.FilePath) : IO String := do
  let output ← IO.Process.output { cmd := "shasum", args := #["-a", "256", path.toString] }
  unless output.exitCode == 0 do throw (IO.userError output.stderr)
  let digest := (output.stdout.splitOn " ").head!
  unless digest.length == 64 && digest.toList.all (fun c =>
      ('0' ≤ c && c ≤ '9') || ('a' ≤ c && c ≤ 'f')) do
    throw (IO.userError "invalid SHA-256 output")
  return digest

def write (root : System.FilePath) : IO Unit := do
  let checked ← Audit.checkKernelSources (root / "validator/Validator")
  let hashes ← sources.toList.mapM fun (source : String) => do
    return (source, toJson (← digestFile (root / System.FilePath.mk source)))
  let receipt := Json.mkObj [("format", toJson "laser-literal-receipt-v1"),
    ("sha256", Json.mkObj hashes)]
  let destination := root / "showcase/lexer/arm-d/image/literal-receipt.json"
  IO.FS.writeFile destination (receipt.pretty ++ "\n")
  IO.println s!"literal receipt written: {destination}; {sources.size} SHA-256 digests, {checked} Lean sources checked"

end Validator.S3.LiteralReceipt

def main (args : List String) : IO Unit := do
  unless args.length ≤ 1 do throw (IO.userError "usage: lake exe literal-receipt [repository-root]")
  Validator.S3.LiteralReceipt.write (args.headD "..")
