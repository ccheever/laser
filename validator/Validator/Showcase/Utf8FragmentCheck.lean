import Validator.Lower.Utf8Encode

/-!
[inferred] Executable evidence, not a proof: interpret the actual fragment
and compare every result with the Rust oracle stored in the corpus. Independently
compare the lowering with every decoded word and each literal-pool word.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — testing does not replace the word theorem.
-/
open Validator Validator.Showcase

namespace Utf8FragmentCheck
def u32 (data : ByteArray) (p : Nat) : Nat :=
  data[p]!.toNat + 256*data[p+1]!.toNat + 65536*data[p+2]!.toNat + 16777216*data[p+3]!.toNat

def auditImage (path : System.FilePath) : IO Unit := do
  let data ← IO.FS.readBinFile path
  let .ok intended := Lower.Utf8Layout.intended
    | throw (IO.userError "lowering failed")
  if intended.length != 196 || data.size != 976 then
    throw (IO.userError s!"wrong image size: intended={intended.length}, bytes={data.size}")
  let .ok encoded := Lower.Utf8Encode.image
    | throw (IO.userError "instruction encoding failed")
  if encoded.length != 244 then throw (IO.userError "wrong encoded image length")
  for (word,j) in encoded.zipIdx do
    if word != BitVec.ofNat 32 (u32 data (4*j)) then
      throw (IO.userError s!"encoded word {j} differs from frozen image")
  for (ins, j) in intended.zipIdx do
    let word := BitVec.ofNat 32 (u32 data (4*j))
    if Arm64.decode word != some ins then
      throw (IO.userError s!"word {j} mismatch: decoded={repr (Arm64.decode word)} intended={repr ins}")
  for (v, j) in Utf8Program.pool.zipIdx do
    for k in [0:4] do
      if BitVec.ofNat 32 (u32 data (784+16*j+4*k)) != v.extractLsb' (32*k) 32 then
        throw (IO.userError s!"pool {j} word {k} mismatch")
  IO.println "image audit: exact equality of all 196 encoded code words + 48 pool words; all decoder round trips pass"
  (← IO.getStdout).flush

def memory (data : ByteArray) (inputStart paddingStart n : Nat) : Mem := fun addr =>
  let a := addr.toNat
  if a < 256 then 173
  else
    let j := a-256
    if j < n then BitVec.ofNat 8 data[inputStart+j]!.toNat
    else if j < n+64 then BitVec.ofNat 8 data[paddingStart+j-n]!.toNat
    else 173

def checkCorpus (path : System.FilePath) : IO Unit := do
  let data ← IO.FS.readBinFile path
  if data.size < 8 || data.extract 0 8 != "U8FRAG01".toUTF8 then
    throw (IO.userError "bad corpus magic")
  let started ← IO.monoMsNow
  let mut p := 8
  let mut cases := 0
  let mut valid := 0
  let mut invalid := 0
  let mut groups := #[0,0,0]
  let mut inputBytes := 0
  while p < data.size do
    if p+70 > data.size then throw (IO.userError "truncated record header")
    let group := data[p]!.toNat
    let n := u32 data (p+1)
    let expected := data[p+5]!.toNat
    if group > 2 || expected > 1 || p+70+n > data.size then
      throw (IO.userError s!"bad record {cases}")
    let some actual := Utf8Program.runState (memory data (p+70) (p+6) n) ⟨256, n⟩
      | throw (IO.userError s!"fuel exhausted: case={cases}, n={n}")
    if actual.x 0 != BitVec.ofNat 64 expected then
      let bytes := data.extract (p+70) (p+70+n)
      throw (IO.userError s!"mismatch case={cases}, group={group}, n={n}, padding={cases%3}: got {(actual.x 0).toNat}, expected {expected}, bytes={bytes.data}")
    cases := cases+1
    groups := groups.modify group (· + 1)
    if expected = 1 then valid := valid+1 else invalid := invalid+1
    inputBytes := inputBytes+n
    p := p+70+n
    if cases % 25000 = 0 then
      IO.println s!"progress: {cases} records passed"
      (← IO.getStdout).flush
  let elapsed := (← IO.monoMsNow)-started
  IO.println s!"utf8-fragment-check: {cases} records passed; {cases/3} logical cases; valid={valid}, invalid={invalid}; lengths={groups[0]!}, boundaries={groups[1]!}, random={groups[2]!}; {inputBytes} logical bytes; {elapsed} ms"
end Utf8FragmentCheck

def main (args : List String) : IO Unit := do
  if args == ["--audit-only"] then
    Utf8FragmentCheck.auditImage "utf8-fragment/raw/image.bin"
    return
  let corpus := args[0]?.getD "utf8-fragment/raw/cases.bin"
  let image := args[1]?.getD "utf8-fragment/raw/image.bin"
  Utf8FragmentCheck.auditImage image
  Utf8FragmentCheck.checkCorpus corpus
