import Validator.Lower.Variant.StepContract
import Lean

/-!
[observed] The input file is emitted by lower/run_image.c after hardware agrees
with its scalar specification. This executable replays exactly those inputs.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — model/hardware evidence beside proofs.
-/
namespace Validator.Lower.Variant.Check

def hexDigit (c : Char) : Option Nat :=
  if '0' ≤ c && c ≤ '9' then some (c.toNat - '0'.toNat)
  else if 'a' ≤ c && c ≤ 'f' then some (c.toNat - 'a'.toNat + 10) else none

def parseHex (s : String) : Option (Array Byte) := do
  let cs := s.toList.toArray
  if cs.size % 2 != 0 then none else
    (List.range (cs.size / 2)).foldlM (fun acc i => do
      let a ← cs[2*i]?.bind hexDigit
      let b ← cs[2*i+1]?.bind hexDigit
      return acc.push (BitVec.ofNat 8 (16*a+b))) #[]

def untilReturn : Nat → Arm64.State → Option Arm64.State
  | 0, _ => none
  | k+1, s => if s.pc == 0xffff0000 then some s else (Arm64.step s).bind (untilReturn k)

def checkLine (line : String) : Option Nat := do
  let fields := (line.splitOn " ").toArray
  if fields.size != 9 then none else do
    let n ← fields[0]!.toNat?
    let p ← fields[1]!.toNat?
    let ln ← fields[2]!.toNat?
    let ls ← fields[3]!.toNat?
    let src ← parseHex fields[4]!
    let out ← parseHex fields[5]!
    let cursor ← fields[6]!.toNat?
    let flag ← fields[7]!.toNat?
    let expected ← parseHex fields[8]!
    if src.size != n || out.size != 16 || expected.size != 16 then none else do
      let m : Mem := fun addr =>
        let a := addr.toNat
        if 8192 ≤ a && a < 8192+n then src[a-8192]!
        else if 8192+n ≤ a && a < 8192+n+64 then 10
        else if 16384 ≤ a && a < 16400 then out[a-16384]!
        else if 4096 ≤ a && a < 4096+4*Image.words.length then
          ((Image.words[(a-4096)/4]!).ushiftRight (8*((a-4096)%4))).setWidth 8
        else 0
      let args : Showcase.Spec.Args := ⟨8192,n,p,BitVec.ofNat 32 ln,ls,16384⟩
      let fs := Showcase.IdentStep.initial m args
      let s : Arm64.State := {
        mem := m
        pc := 4096
        x := fun r => if h : r.val < 24 then fs.x ⟨r.val, by omega⟩ else if r.val == 30 then 0xffff0000 else 0 }
      let result ← untilReturn (16*n+512) s
      let spec := Showcase.Spec.step m args
      if (result.x 1).toNat != cursor || (result.x 9).toNat != flag ||
          spec.cursor != cursor || spec.wrote != (flag != 0) then none else do
        let addresses := (List.range (n+64)).map (fun i => 8192 + BitVec.ofNat 64 i) ++
          (List.range 636).map (fun i => 4096 + BitVec.ofNat 64 i) ++
          (List.range 48).map (fun i => 16368 + BitVec.ofNat 64 i)
        if !addresses.all (fun a => result.mem a == spec.mem a) then none else
          if !(List.range 16).all (fun i => result.mem (16384 + BitVec.ofNat 64 i) == expected[i]!)
          then none else some addresses.length

end Validator.Lower.Variant.Check

open Validator.Lower.Variant.Check in
def main (args : List String) : IO UInt32 := do
  let [file] := args | IO.eprintln "usage: lake exe lower-check2 <run_image sample file>"; return 2
  let contents ← IO.FS.readFile file
  let mut cases := 0
  let mut bytes := 0
  for line in contents.splitOn "\n" do
    if !line.isEmpty then
      match checkLine line with
      | none => IO.eprintln s!"FAIL: shared sample {cases}"; return 1
      | some count => cases := cases+1; bytes := bytes+count
  IO.println s!"PASS: {cases} shared native/Arm64/Spec samples; {bytes} byte comparisons"
  return 0
