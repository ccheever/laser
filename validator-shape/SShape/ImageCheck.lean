import SShape.Split.ExampleRun

/-! [observed] IO provenance check of every code, gap, pool and padding byte.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — pin the timed bytes independently of semantic rows.
-/
namespace SShape.ImageCheck
open Validator
set_option maxRecDepth 1000000
set_option Elab.async false

def bytes (words : List (BitVec 32)) : ByteArray := ByteArray.mk
  (words.flatMap fun word => (List.range 4).map fun j =>
    UInt8.ofNat ((word.toNat/2^(8*j))%256)).toArray

#eval show IO Unit from do
  let data := bytes shapedImage.words
  let timed ← IO.FS.readBinFile "raw/shape/shaped.bin"
  unless data == timed do throw (IO.userError "shaped construction differs from timed bytes")
  let path : System.FilePath := "raw/shape/shaped-checked-construction.bin"
  IO.FS.writeBinFile path data
  let hash ← IO.Process.output {cmd := "/usr/bin/shasum",args := #["-a","256",path.toString]}
  unless hash.exitCode == 0 && hash.stdout.startsWith
      "19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480" do
    throw (IO.userError s!"shaped SHA-256 mismatch: {hash.stdout}")
  IO.println s!"Shaped typed construction / timed bytes: {shapedImage.words.length} words; {shapedImage.codeWords} code words; {hash.stdout.trimAscii}"

end SShape.ImageCheck
