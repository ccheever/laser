import SPromote.Target

/-!
[observed] Check candidate reconstruction against M0's complete image, then
record its pin. This IO comparison supplies provenance, not semantic refinement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — check every image byte, including its unchanged pool and padding.
-/
namespace SPromote.ImageCheck
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def bytes (words : List (BitVec 32)) : ByteArray :=
  ByteArray.mk (words.flatMap fun word =>
    (List.range 4).map fun j => UInt8.ofNat ((word.toNat / 2^(8*j)) % 256)).toArray

#eval show IO Unit from do
  let bad := (Array.range Target.bundle.code.size).filter (fun index => !Target.decodeBlock index)
  unless bad.isEmpty do throw (IO.userError s!"candidate decoder mismatches: {bad.toList}")
  match Transform.encoded with
  | .error error => throw (IO.userError s!"candidate encoding failed: {repr error}")
  | .ok words =>
    unless words.length == promotedImage.codeWords do throw (IO.userError "candidate code extent differs")
  let data := bytes promotedImage.words
  let path : System.FilePath := "raw/promote/promotion-checked-construction.bin"
  IO.FS.writeBinFile path data
  let timed ← IO.FS.readBinFile "raw/promote/promotion-only.bin"
  unless timed == data do throw (IO.userError "typed candidate differs from timed promotion-only image")
  let result ← IO.Process.output {cmd := "/usr/bin/shasum", args := #["-a","256",path.toString]}
  unless result.exitCode == 0 && result.stdout.startsWith
      "a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a" do
    throw (IO.userError s!"promotion image pin differs: {result.stdout} {result.stderr}")
  IO.println s!"Promotion typed construction / timed bytes: {promotedImage.words.length} words; {Target.bundle.code.size} decoder blocks; {result.stdout.trimAscii}"

end SPromote.ImageCheck
