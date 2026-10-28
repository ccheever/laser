import SClean.Image

/-!
[observed] Compare every image byte with the requested timed image. Kernel
instruction/placement facts are independent of this IO provenance result.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind code, canonical pool and padding to the benchmark image.
-/
namespace SClean.ImageCheck
open Validator
set_option maxRecDepth 1000000

def bytes (words : List (BitVec 32)) : ByteArray := ByteArray.mk
  (words.flatMap fun word => (List.range 4).map fun j =>
    UInt8.ofNat ((word.toNat / 2^(8*j)) % 256)).toArray

#eval show IO Unit from do
  let data := bytes cleanImage.words
  let timed ← IO.FS.readBinFile "raw/clean/promotion-clean.bin"
  unless data == timed do throw (IO.userError "cleanup construction differs from timed image")
  let path : System.FilePath := "raw/clean/clean-checked-construction.bin"
  IO.FS.writeBinFile path data
  let hash ← IO.Process.output {cmd := "/usr/bin/shasum", args := #["-a","256",path.toString]}
  unless hash.exitCode == 0 && hash.stdout.startsWith
      "99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c" do
    throw (IO.userError s!"cleanup image SHA-256 mismatch: {hash.stdout}")
  IO.println s!"Cleanup typed construction / timed bytes: {cleanImage.words.length} words; {cleanImage.codeWords} code words; {hash.stdout.trimAscii}"

end SClean.ImageCheck
