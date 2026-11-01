import SInline.Integration.Sources
import S4V2R.SourceAudit

/-! [inferred] Route (b) extends the existing literal receipt scope by its
prefix of the optimization, direct-scan and layout packages. All source bytes and configuration
are bound at compilation and compared again before and after replay.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep receipt scope explicit and reject stale compiled drivers.
-/
-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — extend the existing receipt boundary to the proved v2 layout.
namespace SInline.Integration
open Lean Elab Term

elab "route_repository_root%" : term => do
  let file ← IO.FS.realPath (← getFileName)
  return toExpr (file.parent.get!.parent.get!.parent.get!.parent.get!.toString)

def repositoryRoot : System.FilePath := System.FilePath.mk route_repository_root%
-- @ref LLP 0002.003.001#713-route-b-integration-s6-and-laser-audit-cover-every-proved-image — dscan extends the same cumulative receipt scope.
def selections : Array String := #["inline", "promote", "clean", "tune", "shape", "dscan", "layout"]

def packages (selection : String) : Array String :=
  #["validator", "validator-s4homes", "validator-s4shape", "validator-s4v2r"] ++
    ((selections.toList.takeWhile (· != selection)).toArray.push selection).map ("validator-" ++ ·)

def roots (selection : String) : Array String :=
  #["showcase/lexer/arm-d/experiments", "showcase/lexer/fragment/ir"] ++ packages selection

def configuration (selection : String) : Array String :=
  (packages selection).flatMap fun package =>
    #["lean-toolchain", "lakefile.toml", "lake-manifest.json"].map (package ++ "/" ++ ·)

def sourceHashes (files : Array String) : IO Json := do
  let mut hashes := []
  -- Stay below macOS ARG_MAX even as the imported proof tree grows.
  for start in [: (files.size + 127) / 128] do
    let batch := files.extract (start * 128) ((start + 1) * 128)
    let output ← IO.Process.output { cmd := "shasum", args :=
      #["-a", "256", "--"] ++ batch.map (fun (file : String) => (repositoryRoot / file).toString) }
    unless output.exitCode == 0 do throw (IO.userError output.stderr)
    let rows := output.stdout.trimAscii.toString.splitOn "\n"
    unless rows.length == batch.size do throw (IO.userError "SHA-256 row count mismatch")
    for (file, row) in batch.toList.zip rows do
      let digest := (row.take 64).toString
      unless digest.length == 64 && digest.toList.all (fun c =>
          ('0' ≤ c && c ≤ '9') || ('a' ≤ c && c ≤ 'f')) do
        throw (IO.userError "invalid SHA-256 output")
      hashes := hashes ++ [(file, toJson digest)]
  return Json.mkObj hashes


def hashes (selection : String) : IO Json := do
  sourceHashes ((← sourceFiles repositoryRoot (roots selection)) ++ configuration selection)

elab "route_receipt_hashes%" selection:str : term => do
  return toExpr (← hashes selection.getString).compress

def checkCompiled (selection snapshot : String) : IO Unit := do
  unless (← hashes selection) == (← IO.ofExcept (Json.parse snapshot)) do
    throw (IO.userError "compiled receipt sources changed; rebuild the receipt executable")

def checkSources (selection : String) : IO Nat := do
  for package in packages selection do
    let config ← IO.FS.readFile (repositoryRoot / package / "lakefile.toml")
    let limit := if package == "validator-tune" then "55000" else "30000"
    let allowed := "moreLeanArgs = [\"-M\", \"" ++ limit ++ "\"]"
    let expected := if package == "validator-s4shape" then 2
      else if #["validator", "validator-s4homes"].contains package then 0 else 1
    unless (config.splitOn allowed).length == expected+1 do
      throw (IO.userError s!"unexpected memory-limit options in {package}")
    S4V2R.Audit.checkLakeOptions (config.replace allowed "")
  let paths ← sourceFiles repositoryRoot (roots selection)
  for path in paths do
    S4V2R.Audit.checkKernelText path (← IO.FS.readFile (repositoryRoot / path))
  return paths.size

end SInline.Integration
