import SInline.Compilation
import SInline.QuoteChecks

/-!
[observed] This build check binds the kernel-checked compilation image to the
M0 bytes. Hashing and file IO are provenance checks, not semantic evidence.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep the timed image and the checked compiler result identical.
-/
namespace SInline.ImageCheck
open Validator Showcase.FragmentV1 Lower.FragmentV1Alloc

def bytes (words : List (BitVec 32)) : ByteArray :=
  ByteArray.mk (words.flatMap fun word =>
    (List.range 4).map fun j => UInt8.ofNat ((word.toNat / 2^(8*j)) % 256)).toArray

#eval show IO Unit from do
  let image := inlineRecipeImage
  let data := bytes image.words
  let path : System.FilePath := "raw/inline/inline-checked-compilation.bin"
  IO.FS.createDirAll "raw/inline"
  IO.FS.writeBinFile path data
  let timedPath : System.FilePath := "raw/inline/inline.bin"
  if ← timedPath.pathExists then
    let timed ← IO.FS.readBinFile timedPath
    unless data == timed do throw (IO.userError "checked compilation image differs from M0 timed bytes")
  else
    IO.println "M0 bytes absent; checking the compiled image against its recorded SHA-256 pin"
  let hash ← IO.Process.output {cmd := "/usr/bin/shasum",args := #["-a","256",path.toString]}
  unless hash.exitCode == 0 do throw (IO.userError hash.stderr)
  unless hash.stdout.startsWith "891e7d97ec0309c198bc34e0e5fe93773d4ecf72a630532a3e3d25273505084c" do
    throw (IO.userError s!"inline image pin changed: {hash.stdout}")
  IO.println s!"Inline checked compilation / M0 bytes: {image.words.length} words; {hash.stdout.trimAscii}"

end SInline.ImageCheck
