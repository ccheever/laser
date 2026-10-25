import Validator.Lower.Utf8Layout

/-!
[inferred] Small executable encoder for the layout's instruction subset.
The audit checks exact words and decoder round trips; this is not a proof.
-- @ref LLP 0002.003#34-producers — the near-identity producer emits the frozen words.
-/
namespace Validator.Lower.Utf8Encode
open Arm64

def regs (base : Nat) (d n : Reg) (m : Reg := 0) : BitVec 32 :=
  BitVec.ofNat 32 (base + d.toNat + 32*n.toNat + 65536*m.toNat)
def sf (w : Width) : Nat := if w == .x64 then 2^31 else 0
def disp (off : Addr) (bits : Nat) : Nat := (off >>> 2).toNat % 2^bits

def maskEncoding (v : BitVec 64) : Option (Nat × Nat) :=
  ((List.range 63).flatMap fun s => (List.range 64).map fun r => (s,r)).find? fun (s,r) =>
    ((1#64 <<< (s+1))-1).rotateRight r == v

def encode : Instr → Option (BitVec 32)
  | .addSub w sub flags d n (.imm v) =>
    if v.toNat < 4096 then some (regs (0x11000000 + sf w +
      (if sub then 2^30 else 0) + (if flags then 2^29 else 0) + 1024*v.toNat) d n)
    else none
  | .addSub w sub flags d n (.shifted m .lsl 0) =>
    some (regs (0x0b000000 + sf w + (if sub then 2^30 else 0) +
      (if flags then 2^29 else 0)) d n m)
  | .logical .x64 .and false d n (.imm v) => do
    let (s,r) ← maskEncoding v
    return regs (0x92400000 + 65536*r + 1024*s) d n
  | .memory true .q d n (.offset off) =>
    if off.toNat % 16 == 0 && off.toNat / 16 < 4096 then
      some (regs (0x3dc00000 + 1024*(off.toNat/16)) d n) else none
  | .literal true d off => some (BitVec.ofNat 32 (0x9c000000 + 32*disp off 19 + d.toNat))
  | .vecMovi d imm false => some (BitVec.ofNat 32
      (0x4f00e400 + 65536*(imm.toNat/32) + 32*(imm.toNat%32) + d.toNat))
  | .vecDup d n none => some (regs 0x4e010c00 d n)
  | .vecTbl d n m => some (regs 0x4e000000 d n m)
  | .vecCompare op d n (some m) => some (regs (match op with
      | .eq => 0x6e208c00 | .hi => 0x6e203400 | .hs => 0x6e203c00) d n m)
  | .vecLogical op d n m => some (regs (match op with
      | .and => 0x4e201c00 | .orr => 0x4ea01c00 | .eor => 0x6e201c00
      | .bic => 0x4e601c00 | .orn => 0x4ee01c00 | .not => 0x6e205800) d n m)
  | .vecShift false 8 d n k =>
    if 0 < k && k ≤ 8 then some (regs (0x6f000400 + 65536*(16-k)) d n) else none
  | .vecExt d n m k =>
    if k < 16 then some (regs (0x6e000000 + 2048*k) d n m) else none
  | .vecReduce .umax d n => some (regs 0x6e30a800 d n)
  | .vecToGP .w32 32 d n 0 => some (regs 0x1e260000 d n)
  | .select .w32 .csinc d n m c => some (regs (0x1a800400 + 4096*c.toNat) d n m)
  | .branch false off => some (BitVec.ofNat 32 (0x14000000 + disp off 26))
  | .branchCond c off => some (BitVec.ofNat 32 (0x54000000 + 32*disp off 19 + c.toNat))
  | .testBranch nz r k off => if k < 64 then some (BitVec.ofNat 32
      (0x36000000 + (if nz then 2^24 else 0) + 2^31*(k/32) +
        2^19*(k%32) + 32*disp off 14 + r.toNat)) else none
  | .branchReg r true => some (regs 0xd65f0000 0 r)
  | _ => none

/-- [inferred] Reject any out-of-range field or unsupported form whose encoding
does not round-trip to precisely the requested decoded instruction. -/
def checkedEncode (i : Instr) : Option (BitVec 32) := do
  let word ← encode i
  if decode word == some i then some word else none

def image : Except String (List (BitVec 32)) := do
  let instructions ← Utf8Layout.intended
  let some code := instructions.mapM checkedEncode | .error "instruction encoding failed"
  return code ++ (Showcase.Utf8Program.pool.flatMap fun v =>
    (List.range 4).map fun k => v.extractLsb' (32*k) 32)
end Validator.Lower.Utf8Encode
