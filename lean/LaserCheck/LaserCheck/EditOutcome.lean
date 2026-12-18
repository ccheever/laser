import LaserCheck.RegionCredits

-- @ref LLP 0049.014.001#revision — one shared backing store, measured
-- in aligned u32 words. No assumption that the read views are disjoint.
namespace Laser.Edit
abbrev Word := BitVec 32
abbrev Heap := Nat → Word
def write (h : Heap) (p : Nat) (v : Word) : Heap := fun i => if i = p then v else h i
abbrev word (v : Nat) := BitVec.ofNat 32 v
abbrev limit := 4294967296
structure View where
  base : Nat
  len : Nat
abbrev Views := Nat → View
structure Input where
  views : Views
  heap : Heap

structure Profile where
  arity : Nat
  edit : Nat

def valid (p : Profile) (v : Views) :=
  p.edit < p.arity ∧
  (∀ i, i < p.arity → (v i).len < limit ∧ (v i).base + (v i).len < 2^62) ∧
  ∀ i, i < p.arity → i ≠ p.edit →
    (v i).len = 0 ∨ (v p.edit).len = 0 ∨
    (v i).base + (v i).len ≤ (v p.edit).base ∨
    (v p.edit).base + (v p.edit).len ≤ (v i).base

structure Answer where
  status : Nat
  heap : Heap

namespace K
structure State where
  views : Views
  heap : Heap
  locals : Nat → Nat
def start (a : Input) : State := ⟨a.views, a.heap, fun _ => 0⟩
def State.set (s : State) (k n : Nat) : State :=
  {s with locals := fun i => if i = k then n else s.locals i}

abbrev Expr := State → Option Nat
abbrev Pred := State → Option Bool
def lit (n : Nat) : Expr := fun _ => some n
def get (i : Nat) : Expr := fun s => some (s.locals i)
def len (v : Nat) : Expr := fun s => some (s.views v).len
def bounded (n : Nat) := if n < limit then some n else none
def binary (f : Nat → Nat → Option Nat) (a b : Expr) : Expr := fun s => do
  let x ← a s
  let y ← b s
  f x y
def add := binary fun x y => bounded (x+y)
def sub := binary fun x y => if y ≤ x then some (x-y) else none
def mul := binary fun x y => bounded (x*y)
def rem := binary fun x y => if y = 0 then none else some (x%y)
def plus := binary fun x y => some ((word x + word y).toNat)
def minus := binary fun x y => some ((word x - word y).toNat)
def times := binary fun x y => some ((x*y)%limit)
def mask := binary fun x y => some (x &&& y)
-- Match eval_pure.rs for the low five bits of a u32 shift count.
def shr := binary fun x y => some (x >>> (y%32))
def cmp (f : Nat → Nat → Bool) (a b : Expr) : Pred := fun s => do
  let x ← a s
  let y ← b s
  return f x y
def eq := cmp (· == ·)
def ne := cmp (· != ·)
def lt := cmp fun x y => decide (x < y)
def le := cmp fun x y => decide (x ≤ y)
def conj (a b : Pred) : Pred := fun s => do if ← a s then b s else return false
def disj (a b : Pred) : Pred := fun s => do if ← a s then return true else b s
def accepts (ps : List Pred) (s : State) : Bool := ps.all fun p => p s == some true

inductive Result where
  | more (s : State)
  | done (a : Answer)
abbrev Cmd := State → Option Result
def set (i : Nat) (x : Expr) : Cmd := fun s => do
  return .more (s.set i (← x s))
def ret (x : Expr) : Cmd := fun s => do return .done ⟨← x s, s.heap⟩
def read (d v : Nat) (x : Expr) : Cmd := fun s => do
  let i ← x s
  if i < (s.views v).len then
    return .more (s.set d (s.heap ((s.views v).base + i)).toNat)
  else none
def store (v : Nat) (x y : Expr) : Cmd := fun s => do
  let i ← x s
  let z ← y s
  if i < (s.views v).len then
    return .more {s with heap := write s.heap ((s.views v).base + i) (word z)}
  else none
def follow (k : Cmd) : Option Result → Option Result
  | some (.more s) => k s
  | other => other
def seq : List Cmd → Cmd
  | [] => fun s => some (.more s)
  | k::ks => fun s => follow (seq ks) (k s)
def branch (p : Pred) (yes no : Cmd) : Cmd := fun s => do
  if ← p s then yes s else no s
-- @ref LLP 0041#invariants-on-dynamic-loops — Pilot checks the
-- invariant after a successful guard, once per entered iteration.
def check (inv : List Pred) (body : Cmd) : Cmd := fun s =>
  if accepts inv s then body s else none
def iterations (iv : Nat) (body : Cmd) : Nat → Nat → Cmd
  | _, 0 => fun s => some (.more s)
  | i, n+1 => fun s => follow (iterations iv body (i+1) n) (body (s.set iv i))
def counted (iv : Nat) (lo hi : Expr) (body : Cmd) : Cmd := fun s => do
  let l ← lo s
  let h ← hi s
  iterations iv body l (h-l) s
def loop (p : Pred) (body : Cmd) : Nat → Cmd
  | 0 => branch p (fun _ => none) (seq [])
  | n+1 => branch p (fun s => follow (loop p body n) (body s)) (seq [])
private def empty : State := ⟨fun _ => ⟨0,0⟩,fun _ => 0,fun _ => 0⟩
#guard shr (lit 7) (lit 32) empty == some 7
#guard (counted 0 (lit 0) (lit 1) (check [eq (get 0) (lit 0)] (seq [])) empty).isSome
#guard (loop (eq (lit 1) (lit 0)) (check [fun _ => some false] (seq [])) 0 empty).isSome
#guard (loop (eq (lit 0) (lit 0)) (check [fun _ => some false] (ret (lit 1))) 1 empty).isNone
end K
end Laser.Edit

-- @ref LLP 0049.014.001#revision — decode the direct image in Lean.
-- Register numbers and control flow are independent of Pilot's listing.
namespace Laser.Edit
inductive Source where
  | base (slot : Nat)
  | count (slot divisor : Nat)
  deriving DecidableEq
abbrev Entry := List (Nat × Source)
namespace Arm
open Laser.RegionCredits (bits dst src rhs signed decodeVector VectorOp vec)

inductive Op where
  | narrow (d a : Nat)
  | mov (d k : Nat)
  | shiftedAdd (d a b shift : Nat)
  | mask (d a b : Nat)
  | subs (d a k : Nat)
  | zero (a target : Nat)
  | ne (target : Nat)
  | load (d a : Nat)
  | store (d a : Nat)
  | transfer (load : Bool) (d a : Nat) (post : Bool)
  | pair (load : Bool) (d b a : Nat)
  | clear (d : Nat)
  | insert (d a : Nat) (high : Bool)
  | window (d a b offset : Nat)
  | widen (d a b n : Nat) (high wide : Bool)
  | table (d a index count : Nat) (full keep : Bool)
  | modular (d a b n : Nat) (sub : Bool)
  | ret
  deriving DecidableEq

private def target (pc w : Nat) : Option Nat :=
  let t := (pc : Int) + signed (bits w 5 19) 19
  if t < 0 then none else some t.toNat

def decodeAt (pc w : Nat) : Option Op := do
  guard (w < 2^32)
  let d := dst w
  let a := src w
  if w == 0xd65f03c0 then return .ret
  if w &&& 0xff000000 == 0xb4000000 && d < 16 then return .zero d (← target pc w)
  if w &&& 0xff00001f == 0x54000001 then return .ne (← target pc w)
  if w &&& 0xffe00000 == 0xd2800000 && d < 16 then return .mov d (bits w 5 16)
  if d < 16 && a < 16 then
    if w &&& 0xfffffc00 == 0x53007c00 then return .narrow d a
    if w &&& 0xffe00000 == 0x8b000000 && rhs w < 16 then
      return .shiftedAdd d a (rhs w) (bits w 10 6)
    if w &&& 0xffe0fc00 == 0x8a000000 && rhs w < 16 then return .mask d a (rhs w)
    if w &&& 0xffc00000 == 0xf1000000 then return .subs d a (bits w 10 12)
    if w &&& 0xfffffc00 == 0xb8404400 && d != a then return .load d a
    -- @ref LLP 0049.017.008#revision — immediate +4 only. A writeback
    -- base cannot also be the register supplying the stored word.
    if w &&& 0xfffffc00 == 0xb8004400 && d != a then return .store d a
  match ← decodeVector w with
  | .single r x 16 load 1 16 => return .transfer load r x true
  | .single r x 16 load 2 0 => return .transfer load r x false
  | .pairQ r b x load 1 32 =>
      guard (x < 16 && r != b)
      return .pair load r b x
  | .splat r 0 => guard (vec r); return .clear r
  | .insert r x lane =>
      guard (vec r && x < 16)
      return .insert r x (lane == 1)
  | .route r l (some b) 8 true _ ids =>
      let offset := bits w 11 4
      guard (w &&& 0xffe08400 == 0x6e000000 && ids == (List.range 16).map (·+offset))
      return .window r l b offset
  | .combine r l b n high true false wide =>
      guard ((n == 8 && !wide) || (n == 16 && wide))
      return .widen r l b n high wide
  | .table r l idx n full keep => return .table r l idx n full keep
  | .modular r l b n true sub =>
      guard (n == 16 || n == 32)
      return .modular r l b n sub
  | _ => none

def decode (ws : List Nat) : Option (List Op) :=
  ws.zipIdx.mapM fun (w,i) => decodeAt i w

-- Four little-endian 32-bit words are one architectural Q register.
-- Subword reads and writes always use these same bits.
structure Q where
  a : Word
  b : Word
  c : Word
  d : Word
def Q.get (q : Q) : Nat → Word
  | 0 => q.a | 1 => q.b | 2 => q.c | _ => q.d
def pack (f : Nat → Word) : Q := ⟨f 0,f 1,f 2,f 3⟩
def Q.byte (q : Q) (i : Nat) := ((q.get (i/4)) >>> (8*(i%4))) &&& 255
def Q.half (q : Q) (i : Nat) := ((q.get (i/2)) >>> (16*(i%2))) &&& 65535
def halves (f : Nat → Word) := pack fun i =>
  (f (2*i) &&& 65535) ||| (f (2*i+1) <<< 16)
-- @ref LLP 0049.015.000#revision — compute every byte from a single
-- snapshot. A short TBX preserves misses only in its low eight bytes.
def tableByte (q : Nat → Q) (d a idx n : Nat) (full keep : Bool) (i : Nat) : Word :=
  let k := ((q idx).byte i).toNat
  if !full && i ≥ 8 then 0
  else if k < 16*n then (q ((a+k/16)%32)).byte (k%16)
  else if keep then (q d).byte i else 0
def table (q : Nat → Q) (d a idx n : Nat) (full keep : Bool) : Q :=
  let f := tableByte q d a idx n full keep
  pack fun i => f (4*i) ||| (f (4*i+1) <<< 8) |||
    (f (4*i+2) <<< 16) ||| (f (4*i+3) <<< 24)
def window (p q : Q) (off : Nat) : Q :=
  let atByte := fun i => if off+i < 16 then p.byte (off+i) else q.byte (off+i-16)
  pack fun i => atByte (4*i) ||| (atByte (4*i+1) <<< 8) |||
    (atByte (4*i+2) <<< 16) ||| (atByte (4*i+3) <<< 24)
def combine (p q : Q) (n : Nat) (high wide : Bool) : Q :=
  let index := fun i => if high then i + 64/n else i
  if wide then pack fun i => p.get i + q.half (index i)
  else halves fun i => p.byte (index i) + q.byte (index i)
def modular (p q : Q) (n : Nat) (sub : Bool) : Q :=
  let f := fun (a b : Word) => if sub then a-b else a+b
  if n == 32 then pack fun i => f (p.get i) (q.get i)
  else halves fun i => f (p.half i) (q.half i)

-- A W parameter retains only its defined low word. Its high half is
-- arbitrary. No X consumer can observe it until a W write defines both.
inductive Gpr where
  | undef
  | partialW (low : Nat)
  | num (value : Nat)
  | ptr (view index : Nat)
def Gpr.w : Gpr → Option Nat
  | .partialW n => some n
  | .num n => some (n%limit)
  | _ => none
def Gpr.x : Gpr → Option Nat
  | .num n => some n
  | _ => none

structure State where
  regs : Nat → Gpr
  q : Nat → Q
  zero : Option Bool
  heap : Heap

def State.set (s : State) (r : Nat) (g : Gpr) :=
  {s with regs := fun i => if i = r then g else s.regs i}
def State.put (s : State) (r : Nat) (v : Q) :=
  {s with q := fun i => if i = r then v else s.q i}

def start (entry : Entry) (a : Input) (q : Nat → Q) : State :=
  entry.foldl (fun s (r,b) => s.set r (match b with
    | .base v => .ptr v 0
    | .count v n => .partialW ((a.views v).len / n)))
    ⟨fun _ => .undef, q, none, a.heap⟩

def fetch (h : Heap) (p : Nat) : Q := ⟨h p,h (p+1),h (p+2),h (p+3)⟩
def save (h : Heap) (p : Nat) (q : Q) :=
  write (write (write (write h p q.a) (p+1) q.b) (p+2) q.c) (p+3) q.d
end Arm
end Laser.Edit
namespace Laser.Edit
namespace Arm

def move (h : Heap) (s : State) (load : Bool) (d p : Nat) : State :=
  if load then s.put d (fetch h p) else {s with heap := save s.heap p (s.q d)}

def access (edit : Nat) (v : Views) (s : State) (load : Bool)
    (r : Nat) (second : Option Nat) (a : Nat) (post : Bool) : Option State := do
  let .ptr j i := s.regs a | none
  let count := if second.isSome then 8 else 4
  if i + count ≤ (v j).len ∧ (load = true ∨ j = edit) then
    let addr := (v j).base+i
    let one := move s.heap s load r addr
    let both := match second with
      | none => one
      | some b => move s.heap one load b (addr+4)
    return if post then both.set a (.ptr j (i+count)) else both
  else none

def step (edit : Nat) (v : Views) (pc : Nat) (s : State) : Op → Option (Nat × State)
  | .narrow d a => do return (pc+1, s.set d (.num (← (s.regs a).w)))
  | .mov d k => some (pc+1,s.set d (.num k))
  -- @ref LLP 0049.015.000#revision — only numeric X reads can
  -- participate in constant construction. No pointer coercions.
  | .shiftedAdd d a b shift => do
    let x ← (s.regs a).x
    let y ← (s.regs b).x
    return (pc+1,s.set d (.num ((x + (y <<< shift)) % 2^64)))
  | .mask d a b => do return (pc+1,s.set d (.num ((← (s.regs a).x) &&& (← (s.regs b).x))))
  | .subs d a k => do
    let x ← (s.regs a).x
    let n := if k ≤ x then x-k else 2^64+x-k
    return (pc+1,{s.set d (.num n) with zero := some (n == 0)})
  | .zero a dest => do return (if (← (s.regs a).x) == 0 then dest else pc+1,s)
  | .ne dest => do return (if ← s.zero then pc+1 else dest,s)
  | .load d a => do
    let .ptr j i := s.regs a | none
    if i < (v j).len then
      return (pc+1, (s.set d (.num (s.heap ((v j).base+i)).toNat)).set a (.ptr j (i+1)))
    else none
  | .store d a => do
    let .ptr j i := s.regs a | none
    guard (j = edit ∧ i < (v j).len)
    let value ← (s.regs d).w
    let next := s.set a (.ptr j (i+1))
    return (pc+1, {next with heap := write s.heap ((v j).base+i) (word value)})
  | .transfer load d a post => do return (pc+1,← access edit v s load d none a post)
  | .pair load d b a => do return (pc+1,← access edit v s load d (some b) a true)
  | .clear d => some (pc+1, s.put d ⟨0,0,0,0⟩)
  | .insert d a high => do
    let x ← (s.regs a).x
    let old := s.q d
    let q := if high then Q.mk old.a old.b (word x) (word (x/limit))
             else Q.mk (word x) (word (x/limit)) old.c old.d
    return (pc+1, s.put d q)
  | .table d a idx n full keep =>
    some (pc+1,s.put d (table s.q d a idx n full keep))
  | .window d a b off => some (pc+1,s.put d (window (s.q a) (s.q b) off))
  | .widen d a b n high wide => some (pc+1,s.put d (combine (s.q a) (s.q b) n high wide))
  | .modular d a b n sub => some (pc+1,s.put d (modular (s.q a) (s.q b) n sub))
  | .ret => none

structure Code where
  ops : List Op
  edit : Nat
  out : Nat

def run (code : Code) (v : Views) : Nat → Nat → State → Option Answer
  | 0, _, _ => none
  | fuel+1, pc, s => do
    let op ← code.ops[pc]?
    match op with
    | .ret => return ⟨← (s.regs code.out).w, s.heap⟩
    | _ =>
      let (next,t) ← step code.edit v pc s op
      run code v fuel next t
end Arm

structure Problem extends Profile where
  pre : List K.Pred
  body : Nat → K.Cmd
  entry : Entry
  out : Nat
  words : List Nat

def Problem.layout (p : Problem) : Bool :=
  p.out < 16 && (p.entry.map Prod.fst).Nodup &&
  p.entry.all fun (r,b) => r < 16 && match b with
    | .base i => i < p.arity
    | .count i d => i < p.arity && d > 0

def Problem.allows (p : Problem) (a : Input) :=
  valid p.toProfile a.views ∧ K.accepts p.pre (K.start a) = true

-- A projection on the complete store, including all untouched addresses.
def Problem.agrees (p : Problem) (a : Input) (ans : Answer) : Prop :=
  (∃ fuel, p.body fuel (K.start a) = some (.done ans)) ∧
  ∃ ops, Arm.decode p.words = some ops ∧ ∀ q, ∃ fuel,
    Arm.run ⟨ops,p.edit,p.out⟩ a.views fuel 0 (Arm.start p.entry a q) = some ans

def Equivalent (p : Problem) :=
  p.layout ∧ (∃ a, p.allows a) ∧ ∀ a, p.allows a → ∃ ans, p.agrees a ans

inductive Decision where
  | stop (status : Nat)
  | enter
  deriving DecidableEq

-- Prefixes have no store operation, even on paths that return early.
abbrev Guard := K.Pred × K.Expr
def dispatch (s : K.State) : List Guard → Option Decision
  | [] => some .enter
  | (p,e)::rest => do
    if ← p s then return .stop (← e s) else dispatch s rest

structure Caller extends Profile where
  guards : List Guard
  order : List Nat

def Caller.args (c : Caller) (a : Input) : Input :=
  ⟨fun i => a.views (c.order[i]?.getD i), a.heap⟩

def Caller.layout (c : Caller) (p : Problem) : Bool :=
  p.layout && c.arity == p.arity && c.order.length == p.arity &&
  c.order.Nodup && c.order.all (· < c.arity) && c.order[p.edit]? == some c.edit

-- The independent specification says precisely which parent shapes
-- enter. It includes a status on each rejected shape.
def Routes (p : Problem) (c : Caller) (spec : Input → Decision) :=
  c.layout p ∧ (∃ a, valid c.toProfile a.views ∧ spec a = .enter) ∧
  ∀ a, valid c.toProfile a.views →
    dispatch (K.start a) c.guards = some (spec a) ∧
    (spec a = .enter → p.allows (c.args a))

def Connected (p : Problem) (c : Caller) (spec : Input → Decision)
    (expect : Input → Answer) :=
  Routes p c spec ∧ ∀ a, valid c.toProfile a.views →
    match spec a with
    | .stop n => expect a = ⟨n,a.heap⟩
    | .enter => p.agrees (c.args a) (expect a)

-- A reusable simulation rule. Each application defines its relation
-- at the loop header and the common postcondition at exit.
theorem simulate {S T : Type} (rel : Nat → S → T → Prop) (done : S → T → Prop)
    (exit : ∀ s t, rel 0 s t → done s t)
    (stride : ∀ n s t, rel (n+1) s t →
      ∃ s' t', rel n s' t' ∧ (done s' t' → done s t)) :
    ∀ n s t, rel n s t → done s t := by
  intro n
  induction n with
  | zero => exact exit
  | succ n ih =>
    intro s t h
    obtain ⟨s',t',h',step⟩ := stride n s t h
    exact step (ih s' t' h')
end Laser.Edit
