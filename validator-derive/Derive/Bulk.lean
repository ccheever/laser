/-!
[inferred] Generic 64-wide bulk forms that a block kernel is assembled from:
lane packing, the serial block driver with a padded last block and a
valid-position mask, early refusal, and compaction of index masks into
ordered 32-bit positions. `Derive.Cert` states the library lemmas about them,
so a kernel built from these forms needs no glue induction of its own.
-/
namespace Derive.Bulk

abbrev Mask := BitVec 64

/-- One bit per element, bit `i` for element `i`. -/
def pack {α : Type} (f : α → Bool) (blk : Vector α 64) : Mask :=
  (List.finRange 64).foldl (fun m i => if f blk[i] then m ||| (1#64 <<< i.val) else m) 0

/-- Low `rem` bits set. -/
def validMask (rem : Nat) : Mask := BitVec.allOnes 64 >>> (64 - min rem 64)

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
        go fuel (r &&& (0x7FFFFFFFFFFFFFFF#64 >>> k.toNat)) (acc.push (base + k.setWidth 32))

/-- The block at offset `off`, elements at or past the end replaced by `pad`. -/
def block {α : Type} (pad : α) (input : Array α) (off : Nat) : Vector α 64 :=
  Vector.ofFn fun i => input.getD (off + i.val) pad

/-- A block step: carry in, block, valid-position mask ↦ carry out, index
mask, refusal. -/
abbrev BlockStep (κ α : Type) := κ → Vector α 64 → Mask → κ × Mask × Bool

def loop {κ α : Type} (pad : α) (f : BlockStep κ α) (input : Array α) :
    Nat → Nat → κ → Array (BitVec 32) → Option (κ × Array (BitVec 32))
  | 0, _, c, acc => some (c, acc)
  | blocks + 1, off, c, acc =>
    let (c', idx, fail) := f c (block pad input off) (validMask (input.size - off))
    if fail then none
    else loop pad f input blocks (off + 64) c' (extract (BitVec.ofNat 32 off) idx acc)

/-- The whole input in `⌈n/64⌉` blocks; no extra block for exact multiples.
`finish` reads the last carry and whether any position was emitted. -/
def run {κ α : Type} (pad : α) (c₀ : κ) (f : BlockStep κ α) (finish : κ → Bool → Bool)
    (input : List α) : Option (List Nat) :=
  let a := input.toArray
  match loop pad f a ((a.size + 63) / 64) 0 c₀ #[] with
  | none => none
  | some (c, out) => if finish c !out.isEmpty then some (out.toList.map BitVec.toNat) else none

end Derive.Bulk
