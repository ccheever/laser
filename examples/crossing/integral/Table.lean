-- @ref LLP 0049.014.000#assessment — prove the arithmetic between
-- the third load and the first store in the linked four-pixel loop.
import RegionCredits

open Laser.RegionCredits
namespace Table
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

-- IMAGE

-- Interpret only the typed operations in this span. Each register
-- holds unsigned lanes in the arrangement of its most recent write.
-- All reads in this proof preserve that arrangement. A high input
-- selects the upper half of the narrow source, never the wide source.
abbrev Bank := Nat → Nat → Nat
def put (r : Bank) (d : Nat) (f : Nat → Nat) : Bank :=
  fun j => if j == d then f else r j

def step (r : Bank) (w : Nat) : Option Bank :=
  match decodeVector w with
  | some (.route d a (some b) 8 true _ ids) =>
    some (put r d fun i =>
      let k := ids[i]?.getD 0
      if k < 16 then r a k else r b (k-16))
  | some (.combine d a b n high true false wide) =>
    some (put r d fun i =>
      let j := if high then i+64/n else i
      (r a (if wide then i else j) + r b j) % (2^(2*n)))
  | some (.modular d a b n true sub) =>
    some (put r d fun i =>
      if sub then (2^n + r a i - r b i % (2^n)) % (2^n) else (r a i + r b i) % (2^n))
  | _ => none

abbrev Byte := BitVec 8
abbrev Pixel := Nat → BitVec 32
abbrev Result := Nat × Nat × Nat × Nat × Nat
def entry (old : Bank) (p : Nat → Nat → Byte) (above : Nat → Pixel) (carry : Pixel) : Bank
  | 0, c => (carry c).toNat
  | 1, _ => 0
  | 2, i => (p (i/4) (i%4)).toNat
  | r, c => if r ≥ 16 && r < 20 then (above (r-16) c).toNat else old r c

def run (r : Bank) (c : Nat) : Option Result := do
  let s ← ((image.drop 10).take 13).foldlM step r
  return (s 16 c, s 17 c, s 18 c, s 19 c, s 0 c)

def spec (a b c d w x y z k : Nat) : Result :=
  let m := 4294967296
  ((w+k+a)%m, (x+k+a+b)%m, (y+k+a+b+c)%m, (z+k+a+b+c+d)%m, (k+a+b+c+d)%m)

-- The local sums all fit in 16 bits. The carry and all four outputs
-- can wrap. In particular the carry is independent of the prior row.
theorem group (a b c d : Byte) (w x y z k : Nat) :
    let m := 4294967296
    let l := (a.toNat+0)%65536
    let h := (b.toNat+a.toNat)%65536
    let t := ((c.toNat+b.toNat)%65536+l)%65536
    let u := ((d.toNat+c.toNat)%65536+h)%65536
    (((w+l)%m+k)%m, ((x+h)%m+k)%m, ((y+t)%m+k)%m, ((z+u)%m+k)%m, (k+u)%m) =
    spec a.toNat b.toNat c.toNat d.toNat w x y z k := by
  have ha := a.isLt
  have hb := b.isLt
  have hc := c.isLt
  have hd := d.isLt
  simp only [spec, Prod.mk.injEq]
  omega

theorem table (old : Bank) (p : Nat → Nat → Byte) (above : Nat → Pixel) (k : Pixel)
    (c : Nat) (h : c < 4) :
    run (entry old p above k) c = some (spec (p 0 c).toNat (p 1 c).toNat
      (p 2 c).toNat (p 3 c).toNat (above 0 c).toNat (above 1 c).toNat
      (above 2 c).toNat (above 3 c).toNat (k c).toNat) := by
  have cases : c=0 ∨ c=1 ∨ c=2 ∨ c=3 := by omega
  have eq := congrArg some (group (p 0 c) (p 1 c) (p 2 c) (p 3 c)
    (above 0 c).toNat (above 1 c).toNat (above 2 c).toNat (above 3 c).toNat (k c).toNat)
  rcases cases with rfl|rfl|rfl|rfl <;> exact eq

-- Compose for any number of complete groups. Abstract the memory
-- edges as fresh loaded pixels and previous-row words. The old scratch
-- values and other channels of carry can differ arbitrarily per group.
structure Tile where
  pixels : Nat → Nat → Byte
  above : Nat → Pixel
  scratch : Bank
  other : Pixel

def sequential : List (Nat × Nat) → Nat → List Nat × Nat
  | [], k => ([], k)
  | (v,w)::xs, k =>
    let n := (k + v) % 4294967296
    let (out,last) := sequential xs n
    ((w+n) % 4294967296 :: out, last)

def inputs (c : Nat) (t : Tile) : List (Nat × Nat) :=
  [0,1,2,3].map fun i => ((t.pixels i c).toNat, (t.above i c).toNat)

def groups (c : Nat) : List Tile → BitVec 32 → Option (List Nat × Nat)
  | [], k => some ([], k.toNat)
  | t::ts, k => do
    let carry := fun i => if i = c then k else t.other i
    let (a,b,d,e,last) ← run (entry t.scratch t.pixels t.above carry) c
    let (ys,final) ← groups c ts (BitVec.ofNat 32 last)
    return (a::b::d::e::ys,final)

theorem row (c : Nat) (h : c < 4) (ts : List Tile) (k : BitVec 32) :
    groups c ts k = some (sequential (ts.flatMap (inputs c)) k.toNat) := by
  induction ts generalizing k with
  | nil => rfl
  | cons t ts ih =>
    simp only [groups, table _ _ _ _ _ h, Option.bind_eq_bind, Option.bind_some,
      ih, spec, BitVec.toNat_ofNat, List.flatMap_cons, inputs, List.map_cons,
      List.map_nil, List.cons_append, List.nil_append, sequential]
    simp [Nat.add_mod_mod, Nat.mod_add_mod, Nat.add_assoc]

#print axioms table
#print axioms row
end Table
