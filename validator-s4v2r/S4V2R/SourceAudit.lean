import S4Homes.SourceAudit
import Lean

/-!
[inferred] Discover local roots from the elaborator's imported module names and
source search path. Receipt execution reuses that exact scope and build location.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit every local source root contributing to the proof.
-/
/-!
[observed] R1/Actual uses two ordinary checked declaration insertions: a safe
view definition and a reflexivity theorem. The kernel checks both, including
conversion against the original image. Only their exact two source lines are
allowed; the remaining bridge body and every other source are scanned.
[observed] R1/Snapshots and R1/ImageSnapshot use unsafe term elaborators only
to quote candidate data. Per-function snapshot equalities and staged resolution,
encoding and compilation theorems kernel-check those candidates; evaluation
never supplies a proof. These receive no declaration-insertion or option
exemption, exactly as S3's snapshot term elaborators receive none.
-/
namespace S4V2R.Audit
open Lean Elab Term

/-- This absolute location is captured at elaboration, never selected by argv. -/
elab "v2r_repository_root%" : term => do
  let file ← IO.FS.realPath (← getFileName)
  return toExpr (file.parent.get!.parent.get!.parent.get!.toString)

def repositoryRoot : System.FilePath := System.FilePath.mk v2r_repository_root%

private def relativeLocal (root path : System.FilePath) : Option String :=
  let pathPrefix := root.toString ++ "/"
  if path.toString.startsWith pathPrefix then
    some (path.toString.drop pathPrefix.length).toString
  else none

private def moduleSources (env : Environment) : IO (Array (String × String)) := do
  let root ← IO.FS.realPath repositoryRoot
  -- Lake's compiler subprocess need not inherit LEAN_SRC_PATH. These are the
  -- package source locations in lakefile.toml; imports select their roots.
  let search : SearchPath := [root / "validator-s4v2r", root / "validator-s4shape", root / "validator-s4homes", root / "validator", root / "showcase/lexer/fragment/ir", root / "showcase/lexer/arm-d/experiments"] ++ (← getSrcSearchPath)
  let mut sources := #[]
  for name in env.header.moduleNames.push env.mainModule do
    if let some path ← search.findModuleWithExt "lean" name then
      let path ← IO.FS.realPath path
      if let some source := relativeLocal root path then
        let mut directory := path
        for _ in name.components do directory := directory.parent.get!
        let some sourceRoot := relativeLocal root directory
          | throw (IO.userError s!"local module has non-local source root: {name}")
        sources := sources.push (source, sourceRoot)
    else
      if let some object ← (← searchPathRef.get).findModuleWithExt "olean" name then
        if (relativeLocal root (← IO.FS.realPath object)).isSome then
          throw (IO.userError s!"cannot resolve local imported source: {name}; audit its source root first")
  unless !sources.isEmpty do throw (IO.userError "audit found no local module sources")
  return sources

private def uniqueSorted (paths : Array String) : Array String :=
  (paths.toList.mergeSort (· ≤ ·)).toArray.foldl
    (fun out path => if out.back? == some path then out else out.push path) #[]

elab "v2r_audited_roots%" : term => do
  return toExpr (uniqueSorted (#["validator-s4v2r"] ++ ((← moduleSources (← getEnv)).map Prod.snd)))

partial def leanSources (root : System.FilePath) : IO (Array System.FilePath) := do
  let mut paths := #[]
  for entry in ← root.readDir do
    if entry.fileName.startsWith "." then continue
    if ← entry.path.isDir then
      paths := paths ++ (← leanSources entry.path)
    else if entry.fileName.endsWith ".lean" then
      paths := paths.push entry.path
  return paths

def sourceFiles (roots : Array String) : IO (Array String) := do
  let mut files := #[]
  for directory in roots do
    for file in ← leanSources (repositoryRoot / directory) do
      let some relative := relativeLocal repositoryRoot file
        | throw (IO.userError s!"non-local source: {file}")
      files := files.push relative
  return uniqueSorted files

/-- Batch hashing avoids spawning one process for each of the proof's modules. -/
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

def buildConfiguration : Array String :=
  #["validator/lean-toolchain", "validator/lakefile.toml", "validator/lake-manifest.json",
    "validator-s4homes/lean-toolchain", "validator-s4homes/lakefile.toml",
    "validator-s4homes/lake-manifest.json",
    "validator-s4shape/lean-toolchain", "validator-s4shape/lakefile.toml", "validator-s4shape/lake-manifest.json",
    "validator-s4v2r/lean-toolchain", "validator-s4v2r/lakefile.toml", "validator-s4v2r/lake-manifest.json"]

/-- The receipt must still describe the sources seen when the audit elaborated.
An old executable cannot simply bless a modified imported proof. -/
def receiptRoots : Array String := #["showcase/lexer/arm-d/experiments",
  "showcase/lexer/fragment/ir", "validator", "validator-s4homes", "validator-s4shape", "validator-s4v2r"]

elab "v2r_receipt_hashes%" : term => do
  return toExpr (← sourceHashes (uniqueSorted ((← sourceFiles receiptRoots) ++ buildConfiguration))).compress

elab "v2r_audited_hashes%" : term => do
  let roots := uniqueSorted (#["validator-s4v2r"] ++ ((← moduleSources (← getEnv)).map Prod.snd))
  let files := uniqueSorted ((← sourceFiles roots) ++ buildConfiguration)
  return toExpr (← sourceHashes files).compress

def checkCompiledSources (snapshot : String) (roots : Array String) : IO Unit := do
  let saved ← IO.ofExcept (Json.parse snapshot)
  let files := uniqueSorted ((← sourceFiles roots) ++ buildConfiguration)
  let current ← sourceHashes files
  unless current == saved do
    throw (IO.userError "compiled audit inputs changed; rebuild with lake exe s4v2-receipt or s4lite-receipt")

-- Numeric spellings keep the denylist from matching its own source. All source
-- text, including comments, is scanned; this module has no exemption.
private def prohibited : Array String :=
  #[[115, 107, 105, 112, 75, 101, 114, 110, 101, 108, 84, 67],
    [97, 100, 100, 68, 101, 99, 108, 87, 105, 116, 104, 111, 117, 116, 67, 104, 101, 99, 107, 105, 110, 103],
    [75, 101, 114, 110, 101, 108, 69, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116]].map
    (fun codes => String.ofList (codes.map Char.ofNat))

private def compact (text : String) : String :=
  String.ofList (text.toList.filter fun c => c.isAlphanum || c == '_')

private def ascii (codes : List Nat) : String := String.ofList (codes.map Char.ofNat)

private def declarationApi : String := ascii [97, 100, 100, 68, 101, 99, 108]
private def booleanSetter : String := ascii [115, 101, 116, 66, 111, 111, 108]
private def optionsScope : String := ascii [119, 105, 116, 104, 79, 112, 116, 105, 111, 110, 115]

def kernelCheckOption : Name := Name.str (Name.str .anonymous "debug") prohibited[0]!

def checkKernelOptions (options : Options) : IO Unit := do
  if options.getBool kernelCheckOption false then
    throw (IO.userError "kernel type checking is disabled in the running process")

elab "v2r_kernel_options%" : term => do
  return toExpr ((← getOptions).getBool kernelCheckOption false)

private def contains (text spelling : String) : Bool := (text.splitOn spelling).length > 1

private def probeStart (path line : String) : Bool :=
  (path == "validator-s4v2r/S4V2R/Axioms.lean" && line == "run_cmd withoutModifyingEnv do") ||
  (path == "validator-s4v2r/S4V2R/LiteralPins.lean" && line.startsWith "def literalInstanceRegression ") ||
  (path == "validator-s4v2r/S4V2R/StatementPins.lean" && line.startsWith "def statementPinRegressions ")

private def quotedFragments (text : String) : String := Id.run do
  let mut quoted := ""
  let mut delimiter : Option Char := none
  let mut escaped := false
  for c in text.toList do
    if let some quote := delimiter then
      if escaped then
        escaped := false
        quoted := quoted.push c
      else if c == '\\' then escaped := true
      else if c == quote then delimiter := none
      else quoted := quoted.push c
    else if c == '"' || c == '\'' then delimiter := some c
  return quoted

private def hasSpelling (text spelling : String) : Bool :=
  contains (compact text) spelling || contains (compact (quotedFragments text)) spelling

private def hasApiSpelling (text spelling : String) : Bool :=
  -- Identifier boundaries avoid treating ordinary adjacent words as an API.
  let tokens := String.ofList (text.toList.map fun c =>
    if c.isAlphanum || c == '_' then c else ' ')
  (tokens.splitOn " ").contains spelling ||
    contains (compact (quotedFragments text)) spelling

private def checkSourceApis (path : System.FilePath) (text : String) : IO Unit := do
  if path.toString == "validator-s4homes/S4Homes/R1/Actual.lean" then
    for kind in #["defnDecl", "thmDecl"] do
      let line := "  " ++ declarationApi ++ " <| ." ++ kind ++ " {"
      unless ((text.splitOn "\n").filter (· == line)).length == 1 do
        throw (IO.userError "R1 bridge insertion allowance must occur exactly once per declaration kind")
  let mut inProbe := false
  let mut outsideProbes := ""
  let mut optionText := ""
  for line in text.splitOn "\n" do
    if probeStart path.toString line then inProbe := true
    else if !line.isEmpty && !(line.startsWith " ") && !(line.startsWith "\t") then
      inProbe := false
    let actualBridge := path.toString == "validator-s4homes/S4Homes/R1/Actual.lean" &&
      (line == "  " ++ declarationApi ++ " <| .defnDecl {" ||
       line == "  " ++ declarationApi ++ " <| .thmDecl {")
    if !inProbe && !actualBridge then outsideProbes := outsideProbes ++ line ++ "\n"
    -- Only these exact scheduling/warning lines may change Boolean options.
    let snapshot := path.toString == "validator/Validator/Lower/FragmentV1Alloc/Snapshots.lean" &&
      line.trimAscii.toString == "let name ← " ++ optionsScope ++ " (fun opts => opts." ++ booleanSetter ++ " `Elab.async false) do"
    let warning := inProbe && path.toString == "validator-s4v2r/S4V2R/Axioms.lean" &&
      line.trimAscii.toString == optionsScope ++ " (fun options => options." ++ booleanSetter ++ " `warn.sorry false) do"
    let bounded := path.toString == "validator-s4v2r/S4V2R/Lite/Stage/Validation/Bounded.lean" &&
      line.trimAscii.toString == "let name ← " ++ optionsScope ++ " (fun opts => opts." ++ booleanSetter ++ " `Elab.async false) do"
    unless snapshot || warning || bounded do optionText := optionText ++ line ++ "\n"
  if hasApiSpelling outsideProbes declarationApi then
    throw (IO.userError s!"declaration insertion outside restored audit probes: {path}")
  if hasApiSpelling optionText booleanSetter || hasApiSpelling optionText optionsScope then
    throw (IO.userError s!"unapproved option setter or scope: {path}")

/-- Join punctuation-separated spelling and string/character fragments as well
as ordinary identifiers. This is a conservative source rule, not a Lean sandbox. -/
def checkKernelText (path : System.FilePath) (text : String) : IO Unit := do
  if path.toString.startsWith "validator/" ||
      path.toString.startsWith "showcase/lexer/fragment/ir/" then
    return ← Validator.S3.Audit.checkKernelText path text
  if path.toString.startsWith "validator-s4homes/" then
    return ← Validator.Lower.FragmentV1.S4Homes.Audit.checkKernelText path text
  checkSourceApis path text
  for spelling in prohibited do
    if hasSpelling text spelling then
      throw (IO.userError s!"unchecked kernel API or option in {path}")

def checkLakeOptions (text : String) : IO Unit := do
  -- These fields can alter all Lean processes, including weak arguments which
  -- Lake omits from dependency traces. The current package needs none of them.
  for field in #["leanOptions", "moreLeanArgs", "weakLeanArgs"] do
    if contains text field then throw (IO.userError s!"unapproved Lake option field: {field}")
  let joined := compact text
  if contains text "-D" && (contains joined "debug" || contains joined prohibited[0]!) then
    throw (IO.userError "kernel-related command-line option in lakefile.toml")

def checkKernelSources (roots : Array String) : IO Nat := do
  checkLakeOptions (← IO.FS.readFile (repositoryRoot / "validator/lakefile.toml"))
  checkLakeOptions (← IO.FS.readFile (repositoryRoot / "validator-s4homes/lakefile.toml"))
  for package in #["validator-s4shape", "validator-s4v2r"] do
    let text ← IO.FS.readFile (repositoryRoot / package / "lakefile.toml")
    let allowed := "moreLeanArgs = [\"-M\", \"30000\"]"
    let expected := if package == "validator-s4shape" then 2 else 1
    unless (text.splitOn allowed).length == expected + 1 do
      throw (IO.userError s!"unexpected memory-limit options in {package}/lakefile.toml")
    checkLakeOptions (text.replace allowed "")
  let files ← sourceFiles roots
  for file in files do
    checkKernelText file (← IO.FS.readFile (repositoryRoot / file))
  return files.size

/-- Exercise the same file-based scanner on a temporary external source root;
never modify the frozen IR to test the gate. -/
def kernelSourceRegressions : IO Unit := do
  for spelling in prohibited do
    let midpoint := spelling.length / 2
    for attack in #[spelling, s!"«{spelling}»",
        s!"[\"{spelling.take midpoint}\", \"{spelling.drop midpoint}\"]",
        s!"Name.str (Name.str .anonymous \"{spelling.take midpoint}\") \"{spelling.drop midpoint}\""] do
      let rejected ← try checkKernelText "external/ir/Probe.lean" attack; pure false catch _ => pure true
      unless rejected do throw (IO.userError "source audit regression accepted an unchecked API")
  for attack in #[declarationApi ++ " (.thmDecl forged)",
      optionsScope ++ " (·." ++ booleanSetter ++ " option true) action",
      booleanSetter ++ " (`debug ++ `" ++ prohibited[0]! ++ ") true"] do
    let rejected ← try checkKernelText "showcase/lexer/fragment/ir/Probe.lean" attack; pure false catch _ => pure true
    unless rejected do throw (IO.userError "external source option/insertion regression failed")
  for attack in #["leanOptions = []", "moreLeanArgs = []", "weakLeanArgs = []",
      "args = [\"-Ddebug." ++ prohibited[0]! ++ "=true\"]"] do
    let rejected ← try checkLakeOptions attack; pure false catch _ => pure true
    unless rejected do throw (IO.userError "Lake option regression failed")
  let rejected ← try checkKernelOptions (Options.empty.set kernelCheckOption true); pure false catch _ => pure true
  unless rejected do throw (IO.userError "running option regression failed")
  IO.FS.withTempDir fun directory => do
    let external := directory / "external" / "ir"
    IO.FS.createDirAll external
    let file := external / "Probe.lean"
    IO.FS.writeFile file prohibited[0]!
    let files ← leanSources directory
    unless files == #[file] do throw (IO.userError "external root discovery regression failed")
    let rejected ← try
      for file in files do checkKernelText file (← IO.FS.readFile file)
      pure false
    catch _ => pure true
    unless rejected do throw (IO.userError "external root file scan regression failed")
  let actual : System.FilePath := "validator-s4homes/S4Homes/R1/Actual.lean"
  let bridge ← IO.FS.readFile (repositoryRoot / actual)
  checkKernelText actual bridge
  for attack in #[bridge ++ "\n" ++ declarationApi ++ " (.thmDecl forged)",
      bridge ++ "\n  " ++ declarationApi ++ " <| .thmDecl {",
      bridge.replace ("  " ++ declarationApi ++ " <| .thmDecl {")
        ("  " ++ declarationApi ++ " <| .axiomDecl {")] do
    let rejected ← try checkKernelText actual attack; pure false catch _ => pure true
    unless rejected do throw (IO.userError "R1 bridge insertion-scope regression failed")
  IO.println "Audit regressions: spelled and assembled unchecked APIs rejected"

end S4V2R.Audit
