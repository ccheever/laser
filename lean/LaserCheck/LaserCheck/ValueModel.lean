import Std

-- @ref LLP 0049.002#revision — closed scalar trial. This file is also
-- the model printed by query region. No user declarations are imported.
namespace Laser.Values
abbrev Word := BitVec 64
abbrev File := Nat → Word
def word (n : Nat) := BitVec.ofNat 64 n
def put (r : File) (i : Nat) (v : Word) : File := fun j => if j = i then v else r j

-- Addresses are bytes. Each memory cell holds the aligned little-endian
-- word at that address. No byte, unaligned or partial operation exists here.
structure Heap where
  atByte : Nat → Word
  writes : List (Nat × Word) := []

def Heap.store (h : Heap) (p : Nat) (v : Word) : Heap :=
  ⟨put h.atByte p v, (p,v)::h.writes⟩

structure Arg where
  base : Nat
  len : Nat
  value : Word

abbrev Args := Nat → Arg
def Arg.addr (a : Arg) (i : Nat) := a.base + 8*i
def Arg.valid (a : Arg) := a.len < 2^32 ∧ a.base % 8 = 0 ∧ a.addr a.len < 2^64

inductive Mode where
  | edit | read | scalar
  deriving DecidableEq, BEq

-- Both sides of the comparison use the same initial heap. Ownership
-- and initialization are external conditions on supplying such a heap.
def allowed (modes : List Mode) (args : Args) (write : Bool) (addr : Nat) :=
  ∃ i k, (modes[i]? = some .edit ∨ (write = false ∧ modes[i]? = some .read)) ∧
          k < (args i).len ∧ addr = (args i).addr k

namespace K

structure State where
  args : Args
  x : File
  h : Heap

def State.set (s : State) (i : Nat) (v : Word) := {s with x := put s.x i v}

inductive Result where
  | more (s : State)
  | done (answer : Word) (heap : Heap)
  | trap

abbrev Expr := State → Word
abbrev Cond := State → Bool
abbrev Cmd := State → Result

def lit (n : Nat) : Expr := fun _ => word n
def var (i : Nat) : Expr := fun s => s.x i
def len (i : Nat) : Expr := fun s => word (s.args i).len
def plus (a b : Expr) : Expr := fun s => a s + b s
def minus (a b : Expr) : Expr := fun s => a s - b s
def xor64 (a b : Expr) : Expr := fun s => a s ^^^ b s
def or64 (a b : Expr) : Expr := fun s => a s ||| b s
def and64 (a b : Expr) : Expr := fun s => a s &&& b s
def eq (a b : Expr) : Cond := fun s => a s == b s
def ne (a b : Expr) : Cond := fun s => !(a s == b s)
def widen (a : Expr) : Expr := fun s => ((a s).setWidth 32).setWidth 64
def lt (a b : Expr) : Cond := fun s => decide (a s < b s)

-- A helper is a closed single-return expression. Evaluate actuals
-- in the caller and resolve formal slots in their own environment.
def call (body : Expr) (args : List Expr) : Expr := fun s =>
  body {s with x := fun i => (args.getD i (lit 0)) s}

def set (i : Nat) (e : Expr) : Cmd := fun s => .more (s.set i (e s))
-- @ref LLP 0049.007#candidate-changes — check the mathematical
-- sum before conversion. A wrapping word would lose the overflow.
def add32 (i : Nat) (a b : Expr) : Cmd := fun s =>
  let n := (a s).toNat + (b s).toNat
  if n < 2^32 then .more (s.set i (word n)) else .trap

def ret (e : Expr) : Cmd := fun s => .done (e s) s.h

def read (dst view : Nat) (index : Expr) : Cmd := fun s =>
  let i := (index s).toNat
  let a := s.args view
  if i < a.len then .more (s.set dst (s.h.atByte (a.addr i))) else .trap

def store (view : Nat) (index value : Expr) : Cmd := fun s =>
  let i := (index s).toNat
  let a := s.args view
  if i < a.len then .more {s with h := s.h.store (a.addr i) (value s)} else .trap

def follow (k : Cmd) : Result → Result
  | .more s => k s
  | r => r

def seq : List Cmd → Cmd
  | [] => .more
  | c::cs => fun s => follow (seq cs) (c s)

def branch (cond : Cond) (yes no : Cmd) : Cmd := fun s => if cond s then yes s else no s

def iterations (body : Cmd) (iv : Nat) : Nat → Nat → Cmd
  | 0, _ => .more
  | n+1, i => fun s => follow (iterations body iv n (i+1)) (body (s.set iv (word i)))

def counted (iv : Nat) (lo hi : Expr) (body : Cmd) : Cmd := fun s =>
  iterations body iv ((hi s).toNat - (lo s).toNat) (lo s).toNat s

end K

namespace Arm

-- Relative word PCs. Only the exact link moves can name x17 and x30.
-- An external link stands for the arbitrary incoming caller address.
inductive Link where
  | outside | target (pc : Nat) | unknown
  deriving DecidableEq, BEq

inductive Op where
  | mov (d n : Nat)
  | copy (d a : Nat)
  | narrow (d a : Nat)
  | add (d a b : Nat)
  | addImm (d a n : Nat)
  | xor64 (d a b : Nat)
  | dec (d a : Nat)
  | cbz (a target : Nat)
  | cond (zero : Bool) (target : Nat)
  | load (d a : Nat) (advance : Bool)
  | store (d a : Nat)
  | save | restore | call (target : Nat) | ret
  deriving DecidableEq, BEq, Repr

def bits (w start count : Nat) := (w >>> start) % 2^count

def dest (pc w start count : Nat) : Option Nat := do
  let offset := bits w start count
  if offset < 2^(count-1) then return pc + offset
  guard (pc + offset ≥ 2^count)
  return pc + offset - 2^count

-- Decode the actual numeric image independently of the simulator and of
-- the source listing. post-index uses exactly +8, with distinct registers.
def decodeAt (pc w : Nat) : Option Op := do
  guard (w < 2^32)
  if w == 0xd65f03c0 then return .ret
  if w == 0xaa1e03f1 then return .save
  if w == 0xaa1103fe then return .restore
  if w &&& 0xfc000000 == 0x94000000 then return .call (← dest pc w 0 26)
  if w &&& 0xff00001e == 0x54000000 then return .cond (w % 2 == 0) (← dest pc w 5 19)
  let d := bits w 0 5
  let a := bits w 5 5
  let b := bits w 16 5
  guard (d < 16)
  if w &&& 0xff000000 == 0xb4000000 then return .cbz d (← dest pc w 5 19)
  if w &&& 0xffe00000 == 0xd2800000 then return .mov d (bits w 5 16)
  if w &&& 0xffe0ffe0 == 0xaa0003e0 && b < 16 then return .copy d b
  guard (a < 16)
  if w &&& 0xffc00000 == 0x91000000 then return .addImm d a (bits w 10 12)
  if w &&& 0xfffffc00 == 0x53007c00 then return .narrow d a
  if w &&& 0xfffffc00 == 0xf1000400 then return .dec d a
  if w &&& 0xfffffc00 == 0xf9400000 then return .load d a false
  if w &&& 0xfffffc00 == 0xf8408400 && d != a then return .load d a true
  if w &&& 0xfffffc00 == 0xf8008400 && d != a then return .store d a
  guard (b < 16)
  if w &&& 0xffe0fc00 == 0x8b000000 then return .add d a b
  if w &&& 0xffe0fc00 == 0xca000000 then return .xor64 d a b
  none

def decode (ws : List Nat) : Option (List Op) :=
  ws.zipIdx.mapM fun (w,pc) => decodeAt pc w

structure State where
  x : File
  h : Heap
  z : Bool
  lr : Link := .outside
  saved : Link := .unknown
  ok : Prop := True

def State.set (s : State) (i : Nat) (v : Word) := {s with x := put s.x i v}
def narrow (v : Word) : Word := (v.setWidth 32).setWidth 64
abbrev Access := Bool → Nat → Prop

def step (permit : Access) (pc : Nat) (s : State) : Op → Link × State
  | .mov d n => (.target (pc+1), s.set d (word n))
  | .copy d a => (.target (pc+1), s.set d (s.x a))
  | .narrow d a => (.target (pc+1), s.set d (narrow (s.x a)))
  | .addImm d a n => (.target (pc+1), s.set d (s.x a + word n))
  | .add d a b => (.target (pc+1), s.set d (s.x a + s.x b))
  | .xor64 d a b => (.target (pc+1), s.set d (s.x a ^^^ s.x b))
  | .dec d a =>
      let v := s.x a - 1
      (.target (pc+1), {s.set d v with z := v == 0})
  | .cbz a t => (.target (if s.x a == 0 then t else pc+1), s)
  | .cond z t => (.target (if s.z == z then t else pc+1), s)
  | .load d a post =>
      let p := s.x a
      let t := s.set d (s.h.atByte p.toNat)
      let u := if post then t.set a (p+8) else t
      (.target (pc+1), {u with ok := s.ok ∧ permit false p.toNat})
  | .store d a =>
      let p := s.x a
      (.target (pc+1), {s.set a (p+8) with
        h := s.h.store p.toNat (s.x d), ok := s.ok ∧ permit true p.toNat})
  | .save => (.target (pc+1), {s with saved := s.lr})
  | .restore => (.target (pc+1), {s with lr := s.saved})
  | .call t => (.target t, {s with lr := .target (pc+1)})
  | .ret => (s.lr, s)

-- Succeed only on an actual outer return. Neither a timeout nor an
-- unknown return address can be mistaken for completion.
def meets (code : List Op) (permit : Access) (out : Nat) (want : K.Result) :
    Nat → Link → State → Prop
  | _, .outside, s => s.ok ∧ want = .done (s.x out) s.h
  | n+1, .target pc, s =>
    match code[pc]? with
    | none => False
    | some op =>
      let (to,t) := step permit pc s op
      meets code permit out want n to t
  | _, _, _ => False

end Arm

inductive Source where
  | base (i : Nat)
  | count (i : Nat)
  | minlen (i j : Nat) (rest : List Nat)
  | value (i : Nat)
  deriving BEq, DecidableEq, Repr

abbrev Entry := List (Nat × Source)

def load (args : Args) (x : File) (b : Nat × Source) : File :=
  put x b.1 (match b.2 with
    | .base i => word (args i).base
    | .value i => (args i).value
    | .count i => word ((args i).len + 2^32 * ((x b.1).toNat / 2^32))
    -- @ref LLP 0049.006#proposal — the caller supplies only W bits.
    | .minlen i j rest =>
      let n := (i::j::rest).foldr (fun k n => min (args k).len n) (2^32-1)
      word (n + 2^32 * ((x b.1).toNat / 2^32)))

structure Problem where
  modes : List Mode
  entry : Entry
  output : Nat
  words : List Nat
  source : K.Cmd

inductive Domain where
  | all | equal
  deriving DecidableEq

def view (modes : List Mode) (i : Nat) := modes[i]? = some .edit ∨ modes[i]? = some .read

def inputs (modes : List Mode) (domain : Domain) (args : Args) :=
  (∀ i, view modes i → (args i).valid) ∧
    (domain = .equal → ∀ i j, view modes i → view modes j → (args i).len = (args j).len)

-- A mathematical upper bound on instructions in the direct scalar model.
-- Separate from the existing per-trial credits and the caller's fuel contract.
def budget (modes : List Mode) (a : Args) :=
  ((modes.zipIdx.map fun (mode,i) => if mode == .scalar then 0 else (a i).len).sum)*16 + 32

-- No X register is bound twice. Link state is separate and the query
-- cannot project a result from that state or from a reserved register.
def Problem.layout (p : Problem) : Bool :=
  p.output < 16 && (p.entry.map Prod.fst).Nodup &&
    p.entry.all fun (reg,src) => reg < 16 && match src with
      | .base i | .count i => p.modes[i]? == some .edit || p.modes[i]? == some .read
      | .minlen i j rest =>
        let ids := i::j::rest
        ids.Nodup && ids.all fun k => p.modes[k]? == some .edit || p.modes[k]? == some .read
      | .value i => p.modes[i]? == some .scalar

-- @ref LLP 0049.002#caller-review-revision — a caller must prove the
-- premise on every actual invocation. Standalone questions stay fixed.
def ClaimWhere (p : Problem) (pre : Args → Prop) : Prop :=
  p.layout ∧ ∃ code, Arm.decode p.words = some code ∧
    ∀ (a : Args), pre a →
    ∀ (h : Heap) (x : File) (flag : Bool),
      Arm.meets code (allowed p.modes a) p.output
        (p.source ⟨a,fun i => (a i).value,h⟩)
        (budget p.modes a) (.target 0) ⟨p.entry.foldl (load a) x,h,flag,.outside,.unknown,True⟩

def Claim (p : Problem) (domain : Domain) : Prop :=
  ClaimWhere p (inputs p.modes domain)

end Laser.Values
