import STune.Image

/-! [observed] IO provenance check of every code, gap, pool and padding byte.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — pin the timed bytes independently of semantic rows.
-/
namespace STune.ImageCheck
open Validator
set_option maxRecDepth 1000000

def bytes (words : List (BitVec 32)) : ByteArray := ByteArray.mk
  (words.flatMap fun word => (List.range 4).map fun j =>
    UInt8.ofNat ((word.toNat/2^(8*j))%256)).toArray

#eval show IO Unit from do
  let data := bytes tunedImage.words
  let timed ← IO.FS.readBinFile "raw/tune/tuned.bin"
  unless data == timed do throw (IO.userError "tuned construction differs from timed bytes")
  let path : System.FilePath := "raw/tune/tuned-checked-construction.bin"
  IO.FS.writeBinFile path data
  let hash ← IO.Process.output {cmd := "/usr/bin/shasum",args := #["-a","256",path.toString]}
  unless hash.exitCode == 0 && hash.stdout.startsWith
      "1d99836c6885d4f59027925249aef8bcc1be303cf5ce0aaba5c8294d80d5428b" do
    throw (IO.userError s!"tuned SHA-256 mismatch: {hash.stdout}")
  IO.println s!"Tuned typed construction / timed bytes: {tunedImage.words.length} words; {tunedImage.codeWords} code words; {hash.stdout.trimAscii}"

end STune.ImageCheck
