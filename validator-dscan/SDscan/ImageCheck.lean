import SDscan.Image
import SDscan.WordTransport

/-! [observed] The kernel pins every staged word; IO pins SHA-256 as in shape.
-- @ref LLP 0002.003#34-producers — external files propose literals, never proofs or axioms.
-/
namespace SDscan.ImageCheck
open Validator Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := dscanSnapshot) "dscan_snapshot%" : term
open Meta Elab Term in
@[term_elab dscanSnapshot] unsafe def elabDscanSnapshot : TermElab := fun _ _ => do
  -- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — fresh checkouts use the tracked complete export.
  let text ← IO.FS.readFile "../showcase/lexer/arm-d/image/dscan/lexer-image.words"
  let lines := (text.splitOn "\n").dropWhile (· != "words")
  let words ← lines.drop 1 |>.flatMap (·.splitOn " ") |>.filter (· != "") |>.toArray |>.mapM fun line => do
    unless line.startsWith "0x" && line.length == 10 do throwError "invalid staged hex word"
    let value := (line.drop 2).toString.toList.foldl (fun n c =>
      n*16 + (if c ≥ '0' && c ≤ '9' then c.toNat-'0'.toNat else c.toNat-'a'.toNat+10)) 0
    return BitVec.ofNat 32 value
  unless words.size == 6105 do throwError "wrong complete staged image length"
  let chunks := (Array.range 96).map fun i => words.extract (64*i) (64*(i+1))
  return toExpr chunks

def staged : Array (Array (BitVec 32)) := dscan_snapshot%

theorem chunks_pin : ImageData.stage4 = staged := by decide +kernel

theorem words_pin : dscanImage.words = staged.toList.flatMap Array.toList :=
  congrArg (fun chunks : Array (Array (BitVec 32)) => chunks.toList.flatMap Array.toList) chunks_pin

def bytes (words : List (BitVec 32)) : ByteArray := ByteArray.mk
  (words.flatMap fun word => (List.range 4).map fun j =>
    UInt8.ofNat ((word.toNat/2^(8*j))%256)).toArray

def sha256 : String := "15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806"

#eval show IO Unit from do
  let data := bytes dscanImage.words
  unless data == bytes (staged.toList.flatMap Array.toList) do
    throw (IO.userError "dscan words differ from tracked export")
  IO.FS.createDirAll "raw"
  let path : System.FilePath := "raw/dscan-checked-construction.bin"
  IO.FS.writeBinFile path data
  let hash ← IO.Process.output {cmd := "/usr/bin/shasum",args := #["-a","256",path.toString]}
  unless hash.exitCode == 0 && hash.stdout.startsWith sha256 do
    throw (IO.userError s!"dscan SHA-256 mismatch: {hash.stdout}")
  IO.println s!"Dscan full literal / tracked export / SHA-256: {dscanImage.words.length} words; {hash.stdout.trimAscii}"

#print axioms chunks_pin
#print axioms words_pin
end SDscan.ImageCheck
