import Std

-- @ref LLP 0047.010.002#proposal — closed little-endian Arm64 model.
-- No parser, typed operations, solver names or proposed edges enter run.
namespace BlockStep

abbrev Word := BitVec 64
abbrev Vec := Word × Word
abbrev Pair := Vec × Vec
abbrev Mem := Nat → Word

-- Indices in Mem count aligned 64-bit words. Bytes within a word run
-- from the least significant byte to the most significant one.
def byte (m : Mem) (a : Nat) : BitVec 8 :=
  (m (a/8)).extractLsb' (8*(a%8)) 8

def readPair (m : Mem) (i : Nat) : Pair :=
  ((m i, m (i+1)), m (i+2), m (i+3))

def writePair (m : Mem) (i : Nat) (r : Pair) : Mem := fun j =>
  if j = i then r.1.1 else if j = i+1 then r.1.2 else
  if j = i+2 then r.2.1 else if j = i+3 then r.2.2 else m j

theorem read_write (m i r) : readPair (writePair m i r) i = r := by
  simp [readPair, writePair]

theorem outside {i j : Nat} (h : j < i ∨ i+4 ≤ j) (m r) :
    writePair m i r j = m j := by
  unfold writePair
  repeat first | rfl | omega | split

theorem unchanged (m i) : writePair m i (readPair m i) = m := by
  funext j
  simp only [readPair, writePair]
  repeat first | rfl | (apply congrArg m; omega) | split

structure State where
  x : Nat → Word
  v : Nat → Vec
  mem : Mem
  zero : Bool
  -- Newest first. Trace the writes even when their data is unchanged.
  stores : List (Nat × Pair) := []
  -- Unaligned or wrapping transfers invalidate the whole computation.
  valid : Bool := true

def set (f : Nat → α) (i : Nat) (v : α) := fun j => if j = i then v else f j

def vecOp (f : Word → Word → Word) (p q : Vec) : Vec :=
  (f p.1 q.1, f p.2 q.2)

def addIndex (base idx : Word) (scale : Nat) := base + (idx <<< scale)

def transfer (load : Bool) (d b a : Nat) (s : State) : State :=
  let p := (s.x a).toNat
  let i := p/8
  let ok := s.valid && p%8 == 0 && p+32 ≤ 2^64
  if load then
    let r := readPair s.mem i
    { s with v := set (set s.v d r.1) b r.2, valid := ok }
  else
    let r := (s.v d, s.v b)
    { s with mem := writePair s.mem i r, stores := (p,r)::s.stores, valid := ok }

def bits (w off n : Nat) := w / 2^off % 2^n

def jump (pc w off n : Nat) : Option Nat :=
  let imm := bits w off n
  if imm < 2^(n-1) then some (pc+imm)
  else if 2^n ≤ pc+imm then some (pc+imm-2^n) else none

-- Compare flags are projected to Z. Only X0..X15 and W0..W15 are
-- modeled as scalars. All 32 vector names are distinct. Pair offset is zero.
def step (pc w : Nat) (s : State) : Option (Nat × State) := do
  guard (w < 2^32)
  let d := bits w 0 5
  let a := bits w 5 5
  let b := bits w 16 5
  let next := pc+1
  if w &&& 0xffe00000 == 0x8b000000 then
    guard (d < 16 && a < 16 && b < 16)
    return (next, {s with x := set s.x d (addIndex (s.x a) (s.x b) (bits w 10 6))})
  if w &&& 0xffbf8000 == 0xad000000 then
    let other := bits w 10 5
    let load := bits w 22 1 == 1
    guard (a < 16 && (!load || d != other))
    return (next, transfer load d other a s)
  if w &&& 0xffe0fc00 == 0x4ea01c00 then
    return (next, {s with v := set s.v d (vecOp (· ||| ·) (s.v a) (s.v b))})
  if w &&& 0xffe0fc00 == 0x6e201c00 then
    return (next, {s with v := set s.v d (vecOp (· ^^^ ·) (s.v a) (s.v b))})
  if w &&& 0xffe0fc00 == 0x4e601c00 then
    return (next, {s with v := set s.v d (vecOp (fun x y => x &&& ~~~y) (s.v a) (s.v b))})
  if w &&& 0xffeffc00 == 0x4e083c00 then
    guard (d < 16)
    let v := if bits w 20 1 == 0 then (s.v a).1 else (s.v a).2
    return (next, {s with x := set s.x d v})
  if w &&& 0xffc00000 == 0xf1000000 then
    guard (d < 16 && a < 16)
    let v := s.x a - BitVec.ofNat 64 (bits w 10 12)
    return (next, {s with x := set s.x d v, zero := v == 0})
  if w &&& 0xffe0fc1f == 0x6b00001f then
    guard (a < 16 && b < 16)
    return (next, {s with zero := (s.x a).setWidth 32 == (s.x b).setWidth 32})
  if w &&& 0xff000000 == 0xb5000000 then
    guard (d < 16)
    let take ← jump pc w 5 19
    return ((if s.x d == 0 then next else take), s)
  if w &&& 0xff00001f == 0x54000001 then
    let take ← jump pc w 5 19
    return ((if s.zero then next else take), s)
  if w &&& 0xfc000000 == 0x14000000 then
    return (← jump pc w 0 26, s)
  none

-- Confine a run to a half-open range. Zero is unsupported, so
-- execution may arrive at an outside PC but cannot take another step.
def clipped (ws : List Nat) (lo hi : Nat) :=
  ws.zipIdx.map fun ⟨w,i⟩ => if lo ≤ i && i < hi then w else 0

-- Execute exactly n steps, with real branch destinations. There
-- is no success for an absent word or an unsupported instruction.
def run (ws : List Nat) : Nat → Nat → State → Option (Nat × State)
  | 0, pc, s => some (pc,s)
  | n+1, pc, s => do
    let w ← ws[pc]?
    let (to,t) ← step pc w s
    run ws n to t

theorem chain {ws i s j t k u n m}
    (a : run ws n i s = some (j,t)) (b : run ws m j t = some (k,u)) :
    run ws (n+m) i s = some (k,u) := by
  induction n generalizing i s with
  | zero =>
    simp [run] at a
    obtain ⟨rfl,rfl⟩ := a
    simpa using b
  | succ n ih =>
    rw [Nat.succ_add, run]
    rw [run] at a
    cases h : ws[i]? with
    | none => simp [h] at a
    | some w =>
      cases h' : step i w s with
      | none => simp [h,h'] at a
      | some z =>
        obtain ⟨pc,v⟩ := z
        simp [h, h'] at a ⊢
        exact ih a

end BlockStep
