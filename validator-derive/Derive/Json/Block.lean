import Derive.Json.Reference
import Derive.Bulk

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
open Derive.Json Derive.Bulk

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

/-- The words' end-of-input rule: an unterminated string or an empty index
refuses (empty input has no block, so its index is empty). -/
def finish (c : Carry) (nonempty : Bool) : Bool := !c.inside && nonempty

def blockModel (input : List Byte) : Option (List Nat) :=
  Bulk.run space Carry.init blockStep finish input

def blockModelFast (input : List Byte) : Option (List Nat) :=
  Bulk.run space Carry.init blockStepFast finish input

end Derive.Json.Block
