import Blocks.Machine
/-!
# Instructions one by one, for `tests/arm.py`

The same states come out of the same seed here and in C. There the processor runs an instruction, here the model does, and both say only a
number that depends on every register, the flags and the memory. Nothing in a program depends on this file.
-/
namespace Blocks.Arm

def next (g : UInt64) : UInt64 × UInt64 :=
  let g := g + 0x9E3779B97F4A7C15
  let z := (g ^^^ (g >>> 30)) * 0xBF58476D1CE4E5B9
  let z := (z ^^^ (z >>> 27)) * 0x94D049BB133111EB
  (z ^^^ (z >>> 31), g)

/-- Often something at an edge, and often the same as before: what random numbers never are. -/
def value (was g : UInt64) : UInt64 × UInt64 :=
  let (a, g) := next g
  let (b, g) := next g
  let edges : Array UInt64 := #[0, 1, 127, 128, 255]
  (match a.toNat % 10 with
    | 0 => 0 | 1 => 0xFFFFFFFFFFFFFFFF | 2 => b &&& 255 | 3 => 0x8000000000000000 | 4 => (b &&& 255) * 0x0101010101010101 | 5 => b % 5 - 2
    | 6 => (List.range 8).foldl (fun x j => x ||| edges.getD ((b >>> (8 * j).toUInt64) % 5).toNat 0 <<< (8 * j).toUInt64) 0
    | 7 => was | _ => b, g)

def values (n : Nat) (g : UInt64) : Array UInt64 × UInt64 := Id.run do
  let mut out := #[]; let mut g := g; let mut was := 0
  for _ in List.range n do
    let (v, g') := value was g
    out := out.push v; g := g'; was := v
  return (out, g)

def Γ₀ (bytes : Nat) : Sig := withRegs { var := fun _ => 1, tmp := fun _ => 1, mem := fun _ => 8 * bytes, ret := 1 }

/-- What there is at the start: `x` as an address or as `i`, and the size of an element. -/
structure Setting where
  word : Nat
  ptr : Nat := 31
  start : Nat := 31
  idx : Nat := 31
  bytes : Nat := 1

def Setting.at' (s : Setting) : Array At :=
  let a := (Array.replicate 31 At.data).setIfInBounds s.ptr (.ptr 0 0)
  ((((a.setIfInBounds s.start (.start 0)).setIfInBounds s.idx (.idx 0)).set! 18 .own).set! 29 .own).set! 30 .own

/-- The steps. A jump becomes: add 1 to `x0` unless it is taken. -/
def Setting.steps (s : Setting) : Except String (S (Γ₀ s.bytes)) := do
  let go : M (Γ₀ s.bytes) Unit := match jumps s.word with
    | some (c, _) => do let c ← c; setX 0 (.pick c (← getX 64 0) (add (← getX 64 0) (lit 64 1)))
    | none => one s.word
  return (← (go (base + ·)).run { at' := s.at' }).2

def mixIn (h v : UInt64) : UInt64 := (h ^^^ v) * 0x100000001b3

def word64 (f : Nat → Nat) : UInt64 := (List.range 8).foldl (fun a j => a ||| (f j).toUInt64 <<< (8 * j).toUInt64) 0

/-- Everything after the instruction. Element 3 is turn `i`. -/
def Setting.after (s : Setting) (r : S (Γ₀ s.bytes)) (steps : List (Step (Γ₀ s.bytes))) (seed : UInt64) : List UInt64 :=
  let (x, g) := values 31 seed
  let (f, g) := next g
  let (v, g) := values 64 g
  let (m, _) := values 64 g
  let byte (a : Array UInt64) (n : Nat) : Nat := ((a.getD (n / 8) 0 >>> (8 * (n % 8)).toUInt64) &&& 255).toNat
  let t : Tmp (Γ₀ s.bytes) := fun y l =>
    let q := y - base
    BitVec.ofNat _ (if y < base then 0 else if q < 31 then (if l = 0 then (x.getD q 0).toNat else 0) else if q < 63 then byte v (16 * (q - 31) + l)
      else if q < 67 then (if l = 0 then f.toNat / 2 ^ (66 - q) % 2 else 0) else 0)
  let σ : St (Γ₀ s.bytes) := {
    var := fun _ => 0, len := fun _ => 512 / s.bytes, out := .go
    mem := fun _ a => BitVec.ofNat _ ((List.range s.bytes).foldl (fun n j => n + byte m (s.bytes * a + j) <<< (8 * j)) 0) }
  let (σ, t) := runs 3 steps (σ, t)
  let xs := (List.range 31).map fun q => if q = 18 ∨ q ≥ 29 then 0 else match r.at'.getD q .own with
    | .ptr _ o => (3 * s.bytes + o : Int).toInt64.toUInt64
    | .start _ => 0
    | .idx o => (3 + o : Int).toInt64.toUInt64
    | _ => (t (base + q) 0).toNat.toUInt64
  let flags := (List.range 4).foldl (fun a j => 2 * a + (t (base + 63 + j) 0).toNat) 0
  let vs := (List.range 32).flatMap fun q => let a := (Array.range 16).map fun l => (t (base + 31 + q) l).toNat
                                            [word64 fun j => a.getD j 0, word64 fun j => a.getD (8 + j) 0]
  let ms := (List.range 64).map fun q => word64 fun j => let b := 8 * q + j; (σ.mem 0 (b / s.bytes)).toNat / 2 ^ (8 * (b % s.bytes)) % 256
  xs ++ [flags.toUInt64] ++ vs ++ ms ++ [if σ.out = .go then 0 else 1]

/-- Random words for each line of the table, as far as they have a meaning. -/
def invent (count : Nat) (seed : UInt64) : List (String × Setting) := Id.run do
  let mut g := seed
  let mut out := []
  let free := ["01010100 iiiiiiiiiiiiiiiiiii 0 cccc", "z 011010 o iiiiiiiiiiiiiiiiiii ttttt", "h 011011 o bbbbb iiiiiiiiiiiiii ttttt"]
  let rows := free ++ ((numbers ++ general ++ memory ++ vectors : List (String × (Fields → M (Γ₀ 1) Unit))).map fun x => x.1)
  for p in rows do
    let mut have' := 0
    for _ in List.range (40 * count) do
      if have' ≥ count then break
      let (r, g') := next g
      let (z, g') := next g'
      g := g'
      let letters := p.toList.filter (· ≠ ' ')
      let w := letters.zipIdx.foldl (fun a (c, j) => 2 * a + (if c = '0' then 0 else if c = '1' then 1 else (r >>> j.toUInt64).toNat % 2)) 0
      -- Jumps go over one instruction, or the loop that tests them would be lost.
      let w := if free.head? = some p ∨ free[1]? = some p then w - (w >>> 5 % 2 ^ 19) <<< 5 + 2 <<< 5 else if free[2]? = some p then w - (w >>> 5 % 2 ^ 14) <<< 5 + 2 <<< 5 else w
      let n := w >>> 5 % 32; let m := w >>> 16 % 32; let bytes := 1 <<< (z.toNat % 4)
      let tries : List Setting := [{ word := w }, { word := w, ptr := n, bytes }, { word := w, start := n, idx := m, bytes }, { word := w, idx := n, bytes }]
      -- What it looks at has to be there.
      let ok (s : Setting) : Bool := match s.steps with | .ok r => (reach 1 r.steps).all fun x => 3 + x.2 ≤ 512 / s.bytes | .error _ => false
      if let some s := (if z.toNat / 8 % 2 = 0 then tries else tries.reverse).find? ok then
        out := (p, s) :: out
        have' := have' + 1
  return out.reverse

def Setting.show (s : Setting) : String := s!"{s.word} {s.ptr} {s.start} {s.idx} {s.bytes}"

end Blocks.Arm
