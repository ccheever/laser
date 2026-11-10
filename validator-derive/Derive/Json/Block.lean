import Derive.Json.Reference

/-!
[inferred] An executable model of the 64-byte block algorithm of
`showcase/json/proto/STAGE1.md` ("Algorithm and carried state"), index-only
path (`json_stage1_index` in `stage1.s`): masks as `BitVec 64`, simdjson
5.0.4's subtract/XOR escape calculation, the six-shift prefix XOR, the
scalar-predecessor carry, space padding of the last partial block with a
valid-position mask, and reverse/CLZ index extraction into 32-bit positions.

It models the algorithm, not the registers. Byte classification is by the
reference's predicates; the words' nibble-table classifiers are a D3
obligation (see NOTES.md, which records that their whitespace table also
matches 0xFF). `blockStepFast` adds the words' two semantic fast paths.
-/
namespace Derive.Json.Block
open Derive.Json

abbrev Mask := BitVec 64

/-- One bit per byte, bit `i` for byte `i`: the words' `bitmask` macro. -/
def pack (f : Byte → Bool) (blk : Vector Byte 64) : Mask :=
  (List.finRange 64).foldl (fun m i => if f blk[i] then m ||| (1#64 <<< i.val) else m) 0

def oddBits : Mask := 0xAAAAAAAAAAAAAAAA

/-- simdjson 5.0.4 `json_escape_scanner::next`: the mask of escaped
positions and whether the next block's first byte is escaped. -/
def escapes (bs : Mask) (carry : Bool) : Mask × Bool :=
  let c : Mask := if carry then 1 else 0
  let potential := bs &&& ~~~c
  let code := (((potential <<< 1) ||| oddBits) - potential) ^^^ oddBits
  (code ^^^ (bs ||| c), (code &&& bs).getLsbD 63)

/-- Inclusive prefix XOR by six shifts (the words avoid PMULL). -/
def prefixXor (x : Mask) : Mask :=
  let x := x ^^^ (x <<< 1)
  let x := x ^^^ (x <<< 2)
  let x := x ^^^ (x <<< 4)
  let x := x ^^^ (x <<< 8)
  let x := x ^^^ (x <<< 16)
  x ^^^ (x <<< 32)

/-- State carried from one block to the next (x7, x6, x8 in the words). -/
structure Carry where
  escape : Bool
  inside : Bool
  scalar : Bool
deriving DecidableEq, Repr, Inhabited

def Carry.init : Carry := { escape := false, inside := false, scalar := false }

def fill (b : Bool) : Mask := if b then BitVec.allOnes 64 else 0

/-- The per-block masks, named as in STAGE1.md. -/
structure Masks where
  /-- Unescaped quotes. -/
  Q : Mask
  /-- Inside-string, inclusive of the opening quote. -/
  I : Mask
  O : Mask
  W : Mask
  /-- Scalar predecessor: not an operator, whitespace or unescaped quote. -/
  N : Mask
  ctrl : Mask
  escNext : Bool

def masks (c : Carry) (blk : Vector Byte 64) : Masks :=
  let (esc, escNext) := escapes (pack (· == backslash) blk) c.escape
  let Q := pack (· == quote) blk &&& ~~~esc
  let O := pack isOp blk
  let W := pack isWs blk
  { Q, I := prefixXor Q ^^^ fill c.inside, O, W, N := ~~~(O ||| W) &&& ~~~Q,
    ctrl := pack isCtrl blk, escNext }

/-- One block: the next carry, the index mask, and whether it refuses.
`valid` masks out padding positions of the last partial block. -/
def blockStep (c : Carry) (blk : Vector Byte 64) (valid : Mask) : Carry × Mask × Bool :=
  let m := masks c blk
  let follows := (m.N <<< 1) ||| (if c.scalar then 1 else 0)
  let idx := (m.O ||| (~~~(m.O ||| m.W) &&& ~~~follows)) &&& ~~~(m.I ^^^ m.Q) &&& valid
  ({ escape := m.escNext, inside := m.I.getLsbD 63, scalar := m.N.getLsbD 63 },
   idx, (m.ctrl &&& m.I) != 0)

/-- `blockStep` with the words' fast paths. A block wholly inside a string with
no unescaped quote skips classification: no index, refusal on any control,
and the scalar carry is left stale. The no-backslash and no-quote paths are
the general formulas at zero and are not separate here. -/
def blockStepFast (c : Carry) (blk : Vector Byte 64) (valid : Mask) : Carry × Mask × Bool :=
  let m := masks c blk
  if m.Q == 0 && c.inside then
    ({ c with escape := m.escNext }, 0, m.ctrl != 0)
  else blockStep c blk valid

/-- Positions of set bits in increasing order, offset in 32-bit arithmetic:
reverse once, then CLZ and clear the found bit (`lsr` of 0x7fff…, `and`). -/
def extract (base : BitVec 32) (m : Mask) (acc : Array (BitVec 32)) : Array (BitVec 32) :=
  go 64 m.reverse acc
where
  go : Nat → Mask → Array (BitVec 32) → Array (BitVec 32)
    | 0, _, acc => acc
    | fuel + 1, r, acc =>
      if r == 0 then acc
      else
        let k := r.clz
        go fuel (r &&& (0x7FFFFFFFFFFFFFFF#64 >>> k.toNat))
          (acc.push (base + k.setWidth 32))

/-- Block `j` of the input, with positions at or after `n` replaced by spaces. -/
def block (input : Array Byte) (off : Nat) : Vector Byte 64 :=
  Vector.ofFn fun i => input.getD (off + i.val) space

/-- Low `rem` bits set, for `rem ≤ 64`. -/
def validMask (rem : Nat) : Mask := BitVec.allOnes 64 >>> (64 - min rem 64)

abbrev BlockStepFn := Carry → Vector Byte 64 → Mask → Carry × Mask × Bool

/-- The block loop. `blocks` counts the remaining blocks; `off` is `64·j`. -/
def loop (f : BlockStepFn) (input : Array Byte) :
    Nat → Nat → Carry → Array (BitVec 32) → Option (Carry × Array (BitVec 32))
  | 0, _, c, acc => some (c, acc)
  | blocks + 1, off, c, acc =>
    let (c', idx, fail) := f c (block input off) (validMask (input.size - off))
    if fail then none
    else loop f input blocks (off + 64) c' (extract (BitVec.ofNat 32 off) idx acc)

/-- The block algorithm's tier (ii) result: empty input, an unterminated
string or an empty index refuse; no extra block for exact multiples of 64. -/
def runWith (f : BlockStepFn) (input : List Byte) : Option (List Nat) :=
  let a := input.toArray
  if a.size == 0 then none
  else
    match loop f a ((a.size + 63) / 64) 0 Carry.init #[] with
    | none => none
    | some (c, out) =>
      if c.inside || out.isEmpty then none else some (out.toList.map BitVec.toNat)

def blockModel (input : List Byte) : Option (List Nat) := runWith blockStep input

def blockModelFast (input : List Byte) : Option (List Nat) := runWith blockStepFast input

end Derive.Json.Block
