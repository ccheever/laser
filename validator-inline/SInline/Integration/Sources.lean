import Lean

/-! [inferred] Include tracked and new unignored sources so an unstaged lane can
be checked before handoff. Git's ignore rules exclude scratch drivers and caches.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the source inventory without letting ignored scratch files change it.
-/
namespace SInline.Integration
open Lean

-- Paths remain relative to the checkout, including in linked worktrees.
def sourceFiles (root : System.FilePath) (roots : Array String) : IO (Array String) := do
  let result ← IO.Process.output {
    cmd := "git"
    cwd := some root
    args := #["ls-files", "--cached", "--others", "--exclude-standard", "-z", "--"] ++ roots }
  unless result.exitCode == 0 do throw (IO.userError result.stderr)
  let paths := (result.stdout.splitOn (String.singleton (Char.ofNat 0))).toArray.filter
    (fun path => path.endsWith ".lean")
  return (paths.toList.mergeSort (· ≤ ·)).toArray.foldl
    (fun out path => if out.back? == some path then out else out.push path) #[]

-- Ignored scratch files are outside the inventory, so they must not supply
-- imported local declarations to the audit's kernel environment.
def checkImportedSources (root : System.FilePath) (roots : Array String)
    (env : Lean.Environment) : IO Unit := do
  let files ← sourceFiles root roots
  let search : Lean.SearchPath := roots.toList.map (fun path => root / System.FilePath.mk path) ++
    (← Lean.getSrcSearchPath)
  let checkoutPrefix := root.toString ++ "/"
  for name in env.header.moduleNames.push env.mainModule do
    if let some file ← search.findModuleWithExt "lean" name then
      let file ← IO.FS.realPath file
      if file.toString.startsWith checkoutPrefix then
        let relative := (file.toString.drop checkoutPrefix.length).toString
        unless files.contains relative do
          throw (IO.userError s!"imported local source is outside the audited inventory: {relative}")
    else if let some object ← (← Lean.searchPathRef.get).findModuleWithExt "olean" name then
      if (← IO.FS.realPath object).toString.startsWith checkoutPrefix then
        throw (IO.userError s!"cannot resolve local imported source: {name}")

def sourceInventoryRegressions : IO Unit := IO.FS.withTempDir fun root => do
  let result ← IO.Process.output {cmd := "git", args := #["init", "-q"], cwd := some root}
  unless result.exitCode == 0 do throw (IO.userError result.stderr)
  IO.FS.createDirAll (root / "pkg/raw/nested")
  IO.FS.writeFile (root / ".gitignore") "raw/\n.lake/\n"
  IO.FS.writeFile (root / "pkg/Source.lean") "def source := 1\n"
  let before ← sourceFiles root #["pkg"]
  unless before == #["pkg/Source.lean"] do throw (IO.userError "source discovery regression failed")
  IO.FS.writeFile (root / "pkg/raw/nested/Regenerate.lean") "def scratch := 2\n"
  IO.FS.createDirAll (root / "pkg/.lake")
  IO.FS.writeFile (root / "pkg/.lake/Cache.lean") "def cache := 3\n"
  unless (← sourceFiles root #["pkg"]) == before do
    throw (IO.userError "ignored Lean driver changed the source inventory")
  IO.FS.writeFile (root / "pkg/Added.lean") "def added := 4\n"
  unless (← sourceFiles root #["pkg"]).size == before.size+1 do
    throw (IO.userError "new unignored source was omitted")
  IO.FS.removeFile (root / "pkg/Source.lean")
  unless (← sourceFiles root #["pkg"]) == #["pkg/Added.lean"] do
    throw (IO.userError "removed source remained in the inventory")
  IO.println "Source inventory regressions: ignored drivers/caches excluded; unignored additions/deletions detected"

end SInline.Integration
