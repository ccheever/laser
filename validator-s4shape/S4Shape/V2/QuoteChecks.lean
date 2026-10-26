import S4Shape.V2.CheckedCompilation

/-!
[inferred] Build-time provenance checks, outside the trusted proof boundary.
Constructor comparison catches generator/literal drift; the IR hash pins the
measured serialization; the image hash pins every code/pool/padding byte of
the image used by shape_compiles and the canonical refinement assembly.
Neither evaluator, pretty printer nor hash tool supplies any proof evidence.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep measured artifact identity separate from kernel compilation correctness.
-/
namespace S4Shape.V2.QuoteChecks
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

private def sha256 (bytes : ByteArray) : IO String :=
  IO.FS.withTempFile fun handle path => do
    handle.write bytes
    handle.flush
    let result ← IO.Process.output {cmd := "/usr/bin/shasum",args := #["-a","256",path.toString]}
    unless result.exitCode == 0 do
      throw (IO.userError s!"V2 SHA-256 tool failed: {result.stderr}")
    return (result.stdout.splitOn " ").head!

private def imageBytes (words : List (BitVec 32)) : ByteArray :=
  ByteArray.mk (words.flatMap fun w =>
    (List.range 4).map fun j => UInt8.ofNat ((w.toNat / 2^(8*j)) % 256)).toArray

private def checkGenerator (literal generated : Program) (label : String) : IO Unit := do
  unless literal.functions.map toExpr == (Program.functions generated).map toExpr do
    throw (IO.userError s!"V2 literal function constructors differ from {label}")
  unless reprStr literal == reprStr generated do
    throw (IO.userError s!"V2 program fields/serialization differ from {label}")

#eval do
  let literal : Program := shapeProgram
  let generator : Program := Rewrite.shape "all-no-inline-range"
  let exporter : Program := _root_.shape "all-no-inline-range"
  checkGenerator literal generator "independent port"
  checkGenerator literal exporter "measured exporter"
  let irHash ← sha256 (reprStr literal).toUTF8
  unless irHash == "1d324bd2a502a2d562934965bbc7341d42c974e519059639246c1b278f28170e" do
    throw (IO.userError s!"V2 IR serialization changed: {irHash}")
  let compiled ← match compiler.compile literal with
    | .ok image => pure image
    | .error error => throw (IO.userError s!"V2 checked compiler failed: {repr error}")
  unless compiled.words == shapeImage.words do
    throw (IO.userError "V2 proof image words differ from the checked compiler output")
  let imageHash ← sha256 (imageBytes shapeImage.words)
  unless imageHash == "86e5a35a0284c0024c80ccc7f9a0826ba694dc67a3fe5fdf676a69974199d6ad" do
    throw (IO.userError s!"V2 measured base-compiler image changed: {imageHash}")
  IO.println s!"V2 quote provenance: 18 literal functions match both generators; IR SHA-256 {irHash}; {shapeImage.words.length} image words SHA-256 {imageHash}. Build checks only."

end S4Shape.V2.QuoteChecks
