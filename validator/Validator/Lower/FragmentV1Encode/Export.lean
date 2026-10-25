import Validator.Lower.FragmentV1Encode.Layout
import Lean

/-!
[inferred] Independent manifest and literal-word serialization from a Lean Image.
The SHA-256 helper identifies bytes; equality checks, rather than hashes, bind
both serialized word streams to the Image. The external writer is untrusted.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — export the entire image extent.
-/
namespace Validator.Lower.FragmentV1.Encode
open Arm64 Showcase.FragmentV1 Lean

private instance [DecidableEq ε] [DecidableEq α] : DecidableEq (Except ε α)
  | .ok a, .ok b => if h : a = b then isTrue (congrArg Except.ok h)
    else isFalse (fun e => h (Except.ok.inj e))
  | .error a, .error b => if h : a = b then isTrue (congrArg Except.error h)
    else isFalse (fun e => h (Except.error.inj e))
  | .ok _, .error _ => isFalse (fun e => nomatch e)
  | .error _, .ok _ => isFalse (fun e => nomatch e)

structure Provenance where
  frozenProgramHash : String
  relationHash : String
  machineHash : String
  wordsSha256 : String
  deriving Repr

def wordHex (word : BitVec 32) : String :=
  let digits := Nat.toDigits 16 word.toNat
  "0x" ++ String.ofList (List.replicate (8-digits.length) '0' ++ digits)

def readWord (text : String) : Except String (BitVec 32) := do
  let chars := text.toList
  if chars.take 2 != ['0', 'x'] || chars.length != 10 then throw "invalid hex word length/prefix"
  let value ← (chars.drop 2).foldlM (fun n c =>
    let digit := if '0' ≤ c && c ≤ '9' then some (c.toNat - '0'.toNat)
      else if 'a' ≤ c && c ≤ 'f' then some (c.toNat - 'a'.toNat + 10)
      else none
    match digit with
    | some d => .ok (16*n+d)
    | none => .error "invalid hex digit") 0
  return BitVec.ofNat 32 value

private def jsonNat (n : Nat) : Json := toJson n
private def jsonPool (pool : FragmentV1Machine.PoolOffset) : Json := Json.mkObj [
  ("name", toJson pool.name), ("offset", jsonNat pool.offset), ("bytes", jsonNat pool.bytes)]

def manifest (image : Image) (hashes : Provenance) : Json := Json.mkObj [
  ("format", toJson "laser-arm64-image-v1"), ("symbol", toJson "laser_lex_spans_d"),
  ("words", toJson (image.words.map wordHex)),
  ("codeWords", jsonNat image.codeWords), ("entryOffset", jsonNat image.entryOffset),
  ("codeBitmap", toJson image.codeBitmap), ("pools", toJson (image.poolOffsets.map jsonPool)),
  ("frameBytes", jsonNat image.frameBytes), ("frameAlign", jsonNat image.frameAlign),
  ("entryRegisters", toJson "x0=src x1=n x2=tokens x3=tokenCapacity x4=refusals x5=scratch x6=frames"),
  ("resultRegisters", toJson "x0=ntok x1=nref x2=consumed"),
  ("threshold", toJson "$threshold"),
  ("frozenProgramHash", toJson hashes.frozenProgramHash),
  ("relationHash", toJson hashes.relationHash), ("machineHash", toJson hashes.machineHash),
  ("wordsSha256", toJson hashes.wordsSha256)]

/-- Generated directly from Image.words; this never reads the manifest. -/
def literal (image : Image) : String :=
  "laser-arm64-words-v1\n" ++
  s!"entryOffset {image.entryOffset}\ncodeWords {image.codeWords}\n" ++
  s!"frameBytes {image.frameBytes}\nframeAlign {image.frameAlign}\n" ++
  "codeBitmap " ++ String.intercalate " " (image.codeBitmap.map fun b => if b then "1" else "0") ++ "\n" ++
  String.join (image.poolOffsets.map fun p => s!"pool {p.name} {p.offset} {p.bytes}\n") ++
  "words\n" ++ String.join (image.words.map fun w => wordHex w ++ "\n")

def readLiteralWords (text : String) : Except String (List (BitVec 32)) := do
  let lines := (text.splitOn "\n").filter (· != "")
  match lines.dropWhile (· != "words") with
  | [] => throw "missing words delimiter"
  | _ :: words => words.mapM readWord

def readManifestWords (text : String) : Except String (List (BitVec 32)) := do
  let json ← Json.parse text
  let words ← (← json.getObjVal? "words").getArr?
  words.toList.mapM fun value => do readWord (← value.getStr?)

/-- This checks the actual text, including JSON rendering/parsing, against the
original Image.words. The exporter refuses a serialization that fails it. -/
def ExportEqualsImage (image : Image) (hashes : Provenance) : Prop :=
  readLiteralWords (literal image) = .ok image.words ∧
  readManifestWords (manifest image hashes |>.compress) = .ok image.words

instance (image : Image) (hashes : Provenance) : Decidable (ExportEqualsImage image hashes) :=
  inferInstanceAs (Decidable (_ ∧ _))

def checkedExport (image : Image) (hashes : Provenance) : Except String (String × String) :=
  if ExportEqualsImage image hashes then
    .ok ((manifest image hashes).compress, literal image)
  else .error "serialization differs from Image.words"

theorem checkedExport_sound (image : Image) (hashes : Provenance) (texts : String × String)
    (h : checkedExport image hashes = .ok texts) :
    readLiteralWords texts.2 = .ok image.words ∧
    readManifestWords texts.1 = .ok image.words := by
  unfold checkedExport at h
  split at h
  · rename_i checked
    cases h
    exact checked
  · cases h

/-- The hash covers little-endian image bytes, including pools and padding. -/
def imageBytes (image : Image) : ByteArray := ByteArray.mk <|
  (image.words.flatMap fun (word : BitVec 32) => (List.range 4).map fun k =>
    UInt8.ofNat ((word >>> (8*k)).toNat % 256)).toArray

private def digestFile (path : System.FilePath) : IO String := do
  let output ← IO.Process.output { cmd := "shasum", args := #["-a", "256", path.toString] }
  if output.exitCode != 0 then throw (IO.userError output.stderr)
  let hash := (output.stdout.splitOn " ").head!
  if hash.length != 64 then throw (IO.userError "invalid shasum output")
  return hash

private def digestBytes (bytes : ByteArray) : IO String :=
  IO.FS.withTempFile fun handle path => do
    handle.write bytes
    handle.flush
    digestFile path

/-- Source files are sorted by basename and length-delimited in the frozen-program
hash. This convention includes the adaptation and records it explicitly below. -/
def provenance (root : System.FilePath) (image : Image) : IO Provenance := do
  let ir := root / "showcase/lexer/fragment/ir"
  let entries ← ir.readDir
  let paths := (entries.toList.filter fun e => e.fileName.endsWith ".lean").mergeSort
    (fun a b => a.fileName ≤ b.fileName)
  let mut frozen := ByteArray.empty
  for entry in paths do
    let data ← IO.FS.readBinFile entry.path
    frozen := frozen ++ s!"{entry.fileName}:{data.size}\n".toUTF8 ++ data
  let adaptation ← IO.FS.readBinFile (root / "validator/Validator/Showcase/LexerS3.lean")
  frozen := frozen ++ s!"LexerS3.lean:{adaptation.size}\n".toUTF8 ++ adaptation
  return {
    frozenProgramHash := ← digestBytes frozen,
    relationHash := ← digestFile (root / "validator/Validator/Showcase/FragmentV1Relation.lean"),
    machineHash := ← digestFile (root / "validator/Validator/Showcase/FragmentV1Machine.lean"),
    wordsSha256 := ← digestBytes (imageBytes image) }

/-- Default destination is lane E's real-image directory. Fixture callers must
supply a separate output directory, so a test cannot replace the actual lexer. -/
def exportImage (image : Image) (root : System.FilePath)
    (destination : System.FilePath := root / "showcase/lexer/arm-d/image") : IO Unit := do
  let hashes ← provenance root image
  let texts ← match checkedExport image hashes with
    | .ok texts => pure texts
    | .error message => throw (IO.userError message)
  IO.FS.createDirAll destination
  IO.FS.writeFile (destination / "lexer-image.json") texts.1
  IO.FS.writeFile (destination / "lexer-image.words") texts.2
  -- Check the persisted files as well as the pure serializers.
  let json ← IO.FS.readFile (destination / "lexer-image.json")
  let words ← IO.FS.readFile (destination / "lexer-image.words")
  if readManifestWords json != .ok image.words || readLiteralWords words != .ok image.words then
    throw (IO.userError "persisted export differs from Image.words")
  IO.println s!"exported {image.words.length} words ({4*image.words.length} bytes); full word equality checked"

#print axioms checkedExport_sound
end Validator.Lower.FragmentV1.Encode
