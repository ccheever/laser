-- @ref LLP 0049.019.007#revised-experiment
namespace Laser.Portable

-- One typed operand record per word. Only a branch admits any
-- relocation. Its displacement is relative to that word, not PC+4.
inductive CallOp where
  | push (n : Nat)
  | frame
  | pop (n : Nat)
  | spill (load : Bool) (d e n : Nat)
  | move (d a : Nat)
  | shift (d a n : Nat)
  | offset (d a n : Nat)
  | load (d a n : Nat)
  | branch (link : Bool) (symbol : List Nat)
  deriving DecidableEq

def CallOp.check (entries : List LinkedEntry) (pc word : Nat) (last : Bool) (op : CallOp) : Bool :=
  let fixed := fun v => !last && word == v
  let pair := fun d a => d < 18 && a < 18
  let stack := fun n => 0 < n && n%16 == 0
  match op with
  | .push n => stack n && n ≤ 512 && fixed (0xa9807bfd + 32768*(128-n/8))
  | .frame => fixed 0x910003fd
  | .pop n => stack n && n ≤ 496 && fixed (0xa8c07bfd + 32768*(n/8))
  | .spill readBack d e n => pair d e && (!readBack || d != e) && n ≤ 252 && n%4 == 0 &&
    fixed ((if readBack then 0x294003e0 else 0x290003e0) + d + 1024*e + 32768*(n/4))
  | .move d a => pair d a && fixed (0xaa0003e0 + d + 65536*a)
  | .shift d a n => pair d a && n < 64 && fixed (0xd340fc00 + d + 32*a + 65536*n)
  | .offset d a n => pair d a && n < 4096 && fixed (0x91000000 + d + 32*a + 1024*n)
  | .load d a n => pair d a && n < 16384 && n%4 == 0 && fixed (0xb9400000 + d + 32*a + 1024*(n/4))
  | .branch link symbol =>
    let imm := word%67108864
    link != last && word/67108864 == (if link then 37 else 5) &&
      entries.any fun a => a.symbol == symbol &&
        if imm < 33554432 then pc + 4*imm == a.origin
        else pc == a.origin + 4*(67108864-imm)

-- FP, LR and SP are temporary effects, separate from the scratch
-- declaration. Keep an active frame around each BL. Check each
-- half of a spill before a reload. A tail edge owns no frame.
def balanced : Nat → Bool → List Nat → List CallOp → Bool
  | n, _, _, [] => n == 0
  | n, fp, saved, op::ops =>
    match op with
    | .push size => n == 0 && balanced size false [] ops
    | .frame => n != 0 && balanced n true saved ops
    | .spill loadPair _ _ i =>
      16 ≤ i && i+8 ≤ n &&
        if loadPair then saved.contains i && saved.contains (i+4) && balanced n fp saved ops
        else balanced n fp (i::(i+4)::saved) ops
    | .pop size => n == size && balanced 0 false [] ops
    | .branch true _ => fp && balanced n fp saved ops
    | .branch false _ => n == 0 && ops.isEmpty
    | _ => balanced n fp saved ops

structure Caller where
  symbol : List Nat
  origin : Nat
  offset : Nat
  alignment : Nat
  words : List Nat
  ops : List CallOp

def Caller.bytes (c : Caller) := 4*c.words.length

def Caller.checked (c : Caller) (entries : List LinkedEntry) : Bool :=
  placedEntries entries && decide (c.bytes > 0 ∧ c.alignment ∈ [4,8,16,32,64] ∧
    c.origin % c.alignment = 0 ∧ c.origin + c.bytes ≤ 18446744073709551616 ∧ c.offset%4 = 0) &&
  entries.all (fun a => decide (a.symbol ≠ c.symbol ∧
    (a.origin+a.bytes ≤ c.origin ∨ c.origin+c.bytes ≤ a.origin) ∧
    (a.offset+a.bytes ≤ c.offset ∨ c.offset+c.bytes ≤ a.offset))) &&
  balanced 0 false [] c.ops && c.ops.length == c.words.length &&
  (c.ops.zip c.words).zipIdx.all fun ((op,w),i) =>
    op.check entries (c.origin + 4*i) w (i+1 == c.words.length)
