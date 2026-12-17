
-- @ref LLP 0049.012.009#revision — a closed symbolic execution over
-- words from the selected function. It is a separate obligation from
-- the theorem about the caller. The abstract interpreter is trusted.
namespace Fold.Image

-- p rows processed before entry to this iteration, r remaining.
structure Linear where
  p : Int
  r : Int
  k : Int
  deriving BEq, Repr, Inhabited

def lit (k : Int) : Linear := ⟨0, 0, k⟩
def count : Linear := ⟨4,4,0⟩
def Linear.sub (x y : Linear) : Linear := ⟨x.p-y.p, x.r-y.r, x.k-y.k⟩
def Linear.add (x y : Linear) : Linear := ⟨x.p+y.p, x.r+y.r, x.k+y.k⟩
def Linear.shift (x : Linear) (w : Nat) : Linear :=
  ⟨x.p,x.r,x.k+(x.p-x.r)*w⟩

structure Range where
  lo : Nat
  hi : Nat
  start : Bool
  bad : Bool := false
  deriving Repr

def limit : Nat := 1073741823

-- p and r are nonnegative. p + r ≤ 2^30 - 1. For a fixed r the
-- largest p is either zero or limit-r. Both endpoints vary linearly.
def bounds (q : Range) (x : Linear) : Int × Int :=
  let value (r : Int) := x.r*r+x.k
  let last (r : Int) := value r + x.p*(if q.start then 0 else (limit:Int)-r)
  let a := value q.lo
  let b := value q.hi
  let c := last q.lo
  let d := last q.hi
  (min (min a b) (min c d), max (max a b) (max c d))

def fits (q : Range) (x : Linear) : Bool :=
  let (lo,hi) := bounds q x
  decide (0 ≤ lo ∧ hi < 4294967296)

-- low tracks only W. The upper bits of a u32 passed in X1 are arbitrary.
-- ptr is a byte offset from the immutable input, modulo 2^64.
-- terms is a disjoint union of summands, modulo 2^64. Bits 0..15
-- denote fresh row observations. Bits 16..33 denote incoming partials.
inductive Val where
  | dead
  | low (x : Linear)
  | exact (x : Linear)
  | ptr (x : Linear)
  | test (i : Nat)
  | terms (bits : Nat)
  deriving BEq, Inhabited, Repr

def Val.w : Val → Option Linear
  | .low a | .exact a => some a
  | _ => none

def Val.mask : Val → Option Nat
  | .exact ⟨0,0,0⟩ => some 0
  | .terms m => some m
  | _ => none

def combine (a b : Nat) : Option Nat :=
  if a &&& b == 0 then some (a ||| b) else none

inductive Flag where
  | none
  | aligned (yes : Bool)
  | zero (i : Nat)
  | order (delta : Linear)
  deriving Repr

structure State where
  regs : Array Val
  flags : Flag := .none
  seen : Nat := 0
  deriving Repr

def State.get (s : State) (r : Nat) := s.regs[r]?.getD .dead
def State.put (s : State) (d : Nat) (x : Val) : Option State := do
  guard (d < 18)
  return { s with regs := s.regs.set! d x }

def initial (bad : Bool) : State :=
  { regs := ((Array.replicate 18 Val.dead).set! 0 (.ptr (lit 0))).set! 1
      (.low (if bad then lit (-1) else count)) }

def branch (q : Range) (flags : Flag) (cond : Nat) : Option Bool := do
  match flags with
  | .aligned yes => guard (cond == 0); return yes
  | .order delta =>
    let (lo,hi) := bounds q delta
    match cond with
    | 8 => guard (hi ≤ 0 ∨ 0 < lo); return decide (0 < lo)
    | 2 | 3 => guard (hi < 0 ∨ 0 ≤ lo); return (decide (0 ≤ lo) == (cond == 2))
    | _ => none
  | _ => none

structure Code where
  words : Array Nat
  header : Nat
  packet : List Nat
  input : Nat
  output : Nat
  testZero : Bool
  width : Nat
  split : Bool

def transfers (code : Code) (q : Range) (s : State) : Option State := do
  guard (!q.bad && s.seen < q.lo && s.seen < 16)
  let expect : Linear := ⟨if q.start then 0 else 32, 0, 32*s.seen⟩
  let .ptr x := s.get code.input | none
  guard (bounds q (x.sub expect) == (0,0))
  let v := if code.testZero then Val.test s.seen else Val.terms (1 <<< s.seen)
  let out ← s.put code.output v
  return {out with seen := s.seen + 1}

def update (q : Range) (s : State) (w : Nat) : Option State := do
  let d := w % 32
  let n := (w / 32) % 32
  let m := (w / 65536) % 32
  let a := s.get n
  let b := s.get m
  let op := w &&& 0xffc00000
  let imm : Int := (w / 1024) % 4096
  if w &&& 0xffe0ffe0 == 0xaa0003e0 then
    guard (m < 18 && b != .dead)
    return ← s.put d b
  if [0x52800000,0xd2800000].contains (w &&& 0xffe00000) then
    return ← s.put d (.exact (lit ((w / 32) % 65536 : Nat)))
  if w &&& 0xfffffc1f == 0x7200041f then
    guard (a == Val.low (if q.bad then lit (-1) else count))
    return {s with flags := .aligned (!q.bad)}
  guard (!q.bad)
  if w &&& 0xfffffc1f == 0xf100001f then
    let .test i := a | none
    return {s with flags := .zero i}
  let data := w &&& 0xffe0fc00
  if data == 0x9a801400 then
    guard (n == m)
    let .zero i := s.flags | none
    return ← s.put d (.terms (← combine (← a.mask) (1 <<< i)))
  if data == 0x8b000000 then
    return ← s.put d (.terms (← combine (← a.mask) (← b.mask)))
  if data == 0x8b204c00 then
    let .ptr x := a | none
    let y ← b.w
    return ← s.put d (.ptr (x.add ⟨8*y.p,8*y.r,8*y.k⟩))
  if op == 0x91000000 || op == 0xd1000000 then
    let .ptr x := a | none
    return ← s.put d (.ptr (x.add (lit (if op == 0x91000000 then imm else -imm))))
  let reg := data == 0x4b000000 || data == 0x6b000000
  guard (reg || op == 0x11000000 || op == 0x51000000 || op == 0x71000000)
  let x ← a.w
  let y ← if reg then b.w else some (lit imm)
  let v := if op == 0x11000000 then x.add y else x.sub y
  let flags := data == 0x6b000000 || op == 0x71000000
  let next := if flags then {s with flags := .order v} else s
  if flags && d == 31 then return next
  -- An unused speculative subtraction may wrap. Never consume it.
  next.put d (if fits q v then .exact v else .dead)


-- Stop at the first return or the next visit to the main loop header.
-- Exceeding the path budget fails the check. No path is truncated.
structure Path where
  state : State
  back : Bool
  deriving Repr

def displacement (pc field bits : Nat) : Option Nat :=
  if field < 2^(bits-1) then some (pc + field)
  else if 2^bits - field ≤ pc then some (pc + field - 2^bits)
  else none

def step (code : Code) (q : Range) (s : State) (pc w : Nat) :
    Option (State × Nat) := do
  if w == code.packet.headD 0 then
    for u in code.packet, i in [:code.packet.length] do
      guard (code.words[pc+i]? == some u)
    return (← transfers code q s, pc+code.packet.length)
  if w &&& 0xff000010 == 0x54000000 then
    let jump ← branch q s.flags (w % 16)
    let dest ← displacement pc ((w / 32) % 524288) 19
    guard (dest < code.words.size)
    return (s, if jump then dest else pc+1)
  if w &&& 0xfc000000 == 0x14000000 then
    return (s, ← displacement pc (w % 67108864) 26)
  return (← update q s w, pc+1)

def walk (c : Code) (q : Range) : Nat → State → Nat → Option Path
  | 0, _, _ => none
  | k+1, s, pc => do
    let w ← c.words[pc]?
    if w == 0xd65f03c0 then return ⟨s,false⟩
    let (next,to) ← step c q s pc w
    if to == c.header then return ⟨next,true⟩
    walk c q k next to

def run (c : Code) (q : Range) (s : State) (pc : Nat) :=
  walk c q (c.words.size * (c.width + 1)) s pc

-- Guess what is live. No hypothesis from this interpolation is used
-- without rechecking the entry and all possible outgoing paths.
def guess (w : Nat) (a b : Linear) : Linear :=
  ⟨b.r + (b.k - a.k) / (w:Int), a.r, a.k⟩

def role (w d : Nat) (a b : Val) : Val :=
  match a,b with
  | .ptr x, .ptr y =>
    let z := guess w x y
    if z.p == 0 || z.p == 32 then .ptr z else .dead
  | .exact ⟨0,0,0⟩, .terms _ => .terms (1 <<< (16+d))
  | .exact x, .exact y => .exact (guess w x y)
  | _, _ => match a.w, b.w with
    | some x, some y => .low (guess w x y)
    | _, _ => .dead

def header (w : Nat) (a b : State) : State :=
  {regs := (Array.range 18).map fun i => role w i (a.get i) (b.get i)}

def prior (h : State) := h.regs.foldl (fun mask v =>
  match v with
  | .terms m => mask ||| m
  | _ => mask) 0

def fresh (n : Nat) : Nat := (1 <<< n) - 1

def same (q : Range) (x y : Linear) : Bool :=
  bounds q (x.sub y) == (0,0)

-- At entry every partial is zero. On the back edge it carries its
-- original summand plus a disjoint set of fresh row contributions.
def relates (c : Code) (q : Range) (h s : State) : Bool := Id.run do
  let mut used := 0
  for d in [:18] do
    let want := h.get d
    let v := s.get d
    let next := fun (x : Linear) => if q.start then x else x.shift c.width
    match want with
    | .dead => pure ()
    | .terms old =>
      let some m := v.mask | return false
      if q.start then
        if m != 0 then return false
      else
        let rows := m &&& fresh c.width
        if m != (old ||| rows) || (used &&& rows) != 0 then return false
        if c.split && (rows == 0 || (rows &&& (rows-1)) != 0) then return false
        used := used ||| rows
    | .ptr x =>
      let .ptr y := v | return false
      if !same q (next x) y then return false
    | .low x | .exact x =>
      let some y := v.w | return false
      if want == .exact x && v != .exact y then return false
      if !fits ⟨c.width,limit,false,false⟩ x || !same q (next x) y then return false
    | .test _ => return false
  let rows := if q.start then 0 else c.width
  return s.seen == rows && used == fresh rows

def returned (s : State) (before n : Nat) : Bool :=
  s.seen == n && s.get 0 == .exact (lit 0) &&
    (s.get 1).mask == some (before ||| fresh n)

def establish (c : Code) : Option State := do
  let w := c.width
  guard ([1,2,4,8].contains w && c.header > 0 && c.header < c.words.size &&
         c.input < 16 && c.output < 16 && !c.packet.isEmpty)
  let some ⟨err,false⟩ := run c ⟨0,limit,true,true⟩ (initial true) 0 | none
  guard (err.seen == 0 && err.get 0 == .exact (lit 4) && err.get 1 == .exact (lit 0))
  let first : Range := ⟨w,limit,true,false⟩
  let some ⟨start,true⟩ := run c first (initial false) 0 | none
  guard (start.seen == 0)
  let some ⟨once,true⟩ := run c ⟨2*w,limit,true,false⟩ start c.header | none
  let h := header w start once
  guard (relates c first h start)
  let more : Range := ⟨2*w,limit,false,false⟩
  let some ⟨back,true⟩ := run c more h c.header | none
  guard (relates c more h back)
  return h

-- Break the replay into small independent kernel reductions.
def finish (c : Code) (h : State) (r : Nat) : Bool := Id.run do
  let some ⟨short,false⟩ := run c ⟨r,r,true,false⟩ (initial false) 0 | return false
  if !returned short 0 r then return false
  let n := r+c.width
  let some ⟨last,false⟩ := run c ⟨n,n,false,false⟩ h c.header | return false
  return returned last (prior h) n

def pair (c : Code) (r : Nat) : Bool :=
  match establish c with
  | none => false
  | some h => finish c h r && (r+1 ≥ c.width || finish c h (r+1))

def Checked (c : Code) : Prop :=
  (establish c).isSome = true ∧ ∀ r, r < c.width → ∀ h, establish c = some h → finish c h r = true

theorem checked (c : Code) (pairs : ∀ i, 2*i < c.width → pair c (2*i) = true)
    (good : (establish c).isSome = true) : Checked c := by
  refine ⟨good, ?_⟩
  intro r hr h hh
  have pass := pairs (r/2) (by omega)
  simp [pair, hh] at pass
  rcases show r = 2*(r/2) ∨ r = 2*(r/2)+1 by omega with left | right
  · exact (congrArg (finish c h) left).trans pass.1
  · have tail := pass.2.resolve_left (by omega)
    exact (congrArg (finish c h) right).trans tail

end Fold.Image
