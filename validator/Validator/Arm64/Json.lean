import Validator.Arm64.Types
import Lean.Data.Json

namespace Validator.Arm64
open Lean

-- @ref LLP 0002.003#4-sequence-gates-and-cost — [inferred] explicit finite memory windows support next-phase JSON-lines conformance.
def hex {n : Nat} (v : BitVec n) : String := Id.run do
  let digits := "0123456789abcdef".toList.toArray
  let mut out := "0x"
  for i in (List.range ((n+3)/4)).reverse do
    out := out.push digits[((v >>> (4*i)).toNat % 16)]!
  return out

private def parseHex (n : Nat) (j : Json) : Except String (BitVec n) := do
  let s ← j.getStr?
  if !s.startsWith "0x" then throw "expected 0x-prefixed hex string"
  let chars := s.toList.drop 2
  if chars.length != (n+3)/4 then throw s!"expected {(n+3)/4} hex digits"
  let mut value := 0
  for c in chars do
    let d := if '0' ≤ c && c ≤ '9' then c.toNat - '0'.toNat
      else if 'a' ≤ c && c ≤ 'f' then c.toNat - 'a'.toNat + 10
      else if 'A' ≤ c && c ≤ 'F' then c.toNat - 'A'.toNat + 10 else 16
    if d >= 16 then throw "invalid hex digit"
    value := value*16+d
  if value >= 2^n then throw "hex value out of range"
  return BitVec.ofNat n value

/-- [inferred] Total memory cannot be serialized; caller selects byte addresses.
Unlisted bytes parse as zero. Registers have fixed-width hex strings. -/
def State.toJson (s : State) (addresses : List Addr := []) : Json :=
  let flags : BitVec 4 := (if s.flags.n then 8 else 0) ||| (if s.flags.z then 4 else 0) |||
    (if s.flags.c then 2 else 0) ||| (if s.flags.v then 1 else 0)
  Json.mkObj [("x", Lean.toJson ((List.finRange 31).map (fun i => hex (s.x i)))),
    ("sp", Lean.toJson (hex s.sp)), ("pc", Lean.toJson (hex s.pc)), ("nzcv", Lean.toJson (hex flags)),
    ("v", Lean.toJson ((List.finRange 32).map (fun i => hex (s.v i)))),
    ("mem", Lean.toJson (addresses.map fun a => Json.mkObj [("addr", Lean.toJson (hex a)), ("byte", Lean.toJson (hex (s.mem a)))]))]

def State.fromJson (j : Json) : Except String State := do
  let xs ← (← j.getObjVal? "x").getArr?
  let vs ← (← j.getObjVal? "v").getArr?
  if xs.size != 31 || vs.size != 32 then throw "expected 31 X and 32 V registers"
  let xs ← xs.mapM (parseHex 64)
  let vs ← vs.mapM (parseHex 128)
  let sp ← parseHex 64 (← j.getObjVal? "sp")
  let pc ← parseHex 64 (← j.getObjVal? "pc")
  let flags ← parseHex 4 (← j.getObjVal? "nzcv")
  let bytes ← (← j.getObjVal? "mem").getArr?
  let mut mem : Mem := fun _ => 0
  for entry in bytes do
    let a ← parseHex 64 (← entry.getObjVal? "addr")
    let b ← parseHex 8 (← entry.getObjVal? "byte")
    mem := mem.writeLE a 1 b
  let f : Flags := ⟨flags.getLsbD 3, flags.getLsbD 2, flags.getLsbD 1, flags.getLsbD 0⟩
  return ⟨(fun i => xs[i.val]!), sp, pc, f, (fun i => vs[i.val]!), mem⟩

end Validator.Arm64
