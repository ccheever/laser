import Validator.Utf8.Spec
import Validator.Utf8.Lookup

/-!
[inferred] Differential evidence, independent of the proof. The corpus is a
sequence of (u32 little-endian length, Rust-valid byte, bytes) records.
Generated bulk input and the Rust generator live under raw/utf8/.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — executable evidence beside the theorem.
-/
open Validator

def main (args : List String) : IO Unit := do
  let path := args.headD "../raw/utf8/cases.bin"
  let data ← IO.FS.readBinFile path
  let mut pos := 0
  let mut count := 0
  let mut accepted := 0
  while pos < data.size do
    let n := data[pos]!.toNat + 256 * data[pos+1]!.toNat +
      65536 * data[pos+2]!.toNat + 16777216 * data[pos+3]!.toNat
    let expected := data[pos+4]! != 0
    pos := pos + 5
    if pos + n > data.size then throw (IO.userError "truncated corpus")
    let bytes := (data.extract pos (pos+n)).data.toList.map (fun b => BitVec.ofNat 8 b.toNat)
    let spec := Utf8.Spec.valid bytes
    let model := Utf8.Lookup.valid bytes
    if spec != expected || model != expected then
      throw (IO.userError s!"case {count}: bytes={bytes.map BitVec.toNat}, rust={expected}, spec={spec}, lookup={model}")
    count := count + 1
    if spec then accepted := accepted + 1
    pos := pos + n
  IO.println s!"utf8-check: {count} cases passed; {accepted} valid / {count-accepted} invalid; Rust = Spec = Lookup"
