-- @ref LLP 0049.017.013.012#known-bits
namespace Batch

-- All immediate aliases reduce to the same rotate and mask fields.
inductive Bits where
  | field (wide signed : Bool) (d a r s : Nat)
  | shift (wide right : Bool) (d a b : Nat)
  | invert (wide : Bool) (d imm : Nat)
  | offset (sub : Bool) (d a b k : Nat)
  | accessX (load vector : Bool) (d a b : Nat) (scaled : Bool)
  | move (wide into : Bool) (d a : Nat)
  | widen (upper unsigned : Bool) (d a n k : Nat)
  deriving DecidableEq

def Bits.decode (w : Nat) : Option Bits := do
  let d := w%32
  let a := w/32%32
  let b := w/65536%32
  let pair := 32*a+d
  let triple := 65536*b+pair
  let wide := decide (w ≥ 2^31)
  let flag := if wide then 2^31 else 0
  let imm := w/32%65536
  if w == flag + 0x12800000 + imm*32+d then
    guard (d < 16)
    return .invert wide d imm
  let into := w/65536%2 == 1
  let base := if wide then 0x9e660000 else 0x1e260000
  if w == base + (if into then 65536 else 0) + pair then
    guard (if into then a < 16 && Quad.allowed d else d < 16 && Quad.allowed a)
    return .move wide into d a
  let upper := w/2^30%2 == 1
  let unsigned := w/2^29%2 == 1
  let size := w/65536%32
  if w == 0x0f00a400 + (if upper then 2^30 else 0) + (if unsigned then 2^29 else 0) + triple then
    guard (Quad.allowed a && Quad.allowed d && size ≥ 8)
    let n := if size ≥ 16 then 16 else 8
    return .widen upper unsigned d a n (size-n)
  guard (a < 16)
  let load := w/2^22%2 == 1
  let scaled := w/4096%2 == 1
  let mem := (if wide then 0xb8206800 else 0x3ca06800) +
    (if load then 2^22 else 0) + (if scaled then 4096 else 0)
  if w == mem + triple then
    guard (b < 16 && (if wide then decide (d < 16) else Quad.allowed d))
    return .accessX load (!wide) d a b scaled
  guard (d < 16)
  let s := w/1024%64
  let r := w/65536%64
  let base := if wide then 0x93400000 else 0x13000000
  if w == base + (if upper then 2^30 else 0) + r*65536 + s*1024 + pair then
    guard (wide || (r < 32 && s < 32))
    return .field wide (!upper) d a r s
  guard (b < 16)
  if w == 0x8b000000 + (if upper then 2^30 else 0) + s*1024 + triple then
    return .offset upper d a b s
  let right := w/1024%2 == 1
  guard (w = flag + 0x1ac02000 + (if right then 1024 else 0) + triple)
  return .shift wide right d a b

end Batch

namespace Batch.Bits

-- Only the demanded bits need to be known. A W source at a
-- boundary gives no information about the corresponding upper X.
def lowBits (r : Env) (count : Option Nat) (a n : Nat) : Option Nat := do
  let raw ← Counts.constant count (← datum r a)
  if n ≤ 32 then return raw % (2^n)
  let .whole _ hi ← r.lookup a | none
  return (raw % 2^32 + (hi % 2^32)*2^32) % 2^n

def extend (signed : Bool) (src dst v : Nat) :=
  let u := v % 2^src
  if signed && 2^(src-1) ≤ u then (2^dst - 2^src)+u else u

-- Non-wrapping fields extract. Wrapping fields insert low bits
-- at a nonzero position and fill below the insertion with zeros.
def fieldValue (signed : Bool) (width r s v : Nat) :=
  if r ≤ s then extend signed (s+1-r) width (v / 2^r)
  else extend signed (s+1) r v * 2^(width-r)

def widened (unsigned : Bool) (n shift v : Nat) :=
  let lift := fun j => extend (!unsigned) n (2*n) (v / 2^(j*n)) * 2^shift % 2^(2*n)
  (List.range (64/n)).foldl (fun acc j => acc + lift j * 2^(j*2*n)) 0

def delta (sub : Bool) (v k : Nat) :=
  let d := (v*2^k) % 2^64
  if sub then (2^64 - d) % 2^64 else d

-- Cancel the unknown base using modular addition. Check the
-- resulting position and its alignment before dividing by four.
def position (j width d : Nat) : Option Nat := do
  let bytes := (4*j+d) % 2^64
  guard (bytes % 4 = 0 ∧ bytes/4 ≤ width ∧ j ≤ width)
  return bytes/4

theorem address {base i j width d k : Nat}
    (ok : position j width d = some k) (room : base + 4*(i+width) < 2^64) :
    k ≤ width ∧ j ≤ width ∧
      (BitVec.ofNat 64 (base+4*(i+j)) + BitVec.ofNat 64 d).toNat = base+4*(i+k) := by
  simp [position,guard,Option.bind_eq_some_iff] at ok
  simp only [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_add_mod,Nat.add_mod_mod]
  omega

-- Bitwise masks over complete word lanes can be removed without
-- inspecting the original sample. All other masks stay symbolic.
def masked (x mask : E) : E :=
  match mask with
  | .lit 0 => .lit 0
  | .lit 4294967295 => x
  | y => .calc .band x y

theorem mask_ok (x mask : E) (a m : Inputs) :
    (masked x mask).eval a m = x.eval a m &&& mask.eval a m := by
  unfold masked
  split
  · simp [E.eval]
  · change x.eval a m = x.eval a m &&& BitVec.allOnes 32
    exact BitVec.and_allOnes.symm
  · rfl

end Batch.Bits
