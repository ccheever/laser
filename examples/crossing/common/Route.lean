-- @ref LLP 0049.017.014#through-the-next-branch
import Return

-- Local graph semantics up to a requested byte read or a named exit.
-- PC is an image byte address. Data arithmetic wraps at register width.
namespace Route
open Return

abbrev Word := BitVec 64
abbrev Regs := Nat → Word
abbrev Code := List (Nat × Nat)

inductive Op where
  | add (d a b : Nat)
  | sub (d a b : Nat)
  | copy (d a : Nat)
  | call (target : Int)
  | cmp (a b : Nat)
  | ne (target : Int)
  | hs (target : Int)
  | byte (a b : Nat)
  | cmpW (a b : Nat)
  | hi (target : Int)
  | copyW (d a : Nat)
  | subW (d a b : Nat)
  | addIndex (d a b : Nat)
  | addImm (d a imm : Nat)
  | imm (d value : Nat)
  | ret (a : Nat)
  | jump (target : Int)
  | eq (target : Int)
  | testMask (a value : Nat)
  | andMask (d a value : Nat)
  | lo (target : Int)
  | selectLoW (d a b : Nat)
  | loadX32 (d a i : Nat)
  | load32 (d a i : Nat)
  | store32 (d a i : Nat)
  | add32 (d a imm : Nat)
  deriving DecidableEq

def condTarget (pc w : Nat) : Int :=
  let off := (w / 32 % 0x80000 : Nat)
  (pc : Int) + 4 * ((off : Int) - if off ≥ 0x40000 then 0x80000 else 0)

def decode (pc w : Nat) : Option Op := do
  guard (w < 2^32 && pc % 4 == 0)
  if w / 0x4000000 == 0x25 then return .call (branch pc w)
  if w &&& 0xff00001f == 0x54000001 then return .ne (condTarget pc w)
  if w &&& 0xff00001f == 0x54000002 then return .hs (condTarget pc w)
  guard (src w != 31)
  if w &&& 0xffe0ffe0 == 0xaa0003e0 && dst w != 31 then return .copy (dst w) (src w)
  guard (base w != 31)
  if w &&& 0xffe0fc1f == 0xeb00001f then return .cmp (base w) (src w)
  if w &&& 0xffe0fc00 == 0x38e06800 then return .byte (base w) (src w)
  guard (dst w != 31)
  if w &&& 0xffe0fc00 == 0x8b000000 then return .add (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0xcb000000 then return .sub (dst w) (base w) (src w)
  none

structure Convention where
  target : Nat
  ptr : Nat
  len : Nat
  result : Nat
  preserved : Nat → Bool

structure State where
  r : Regs
  flags : Option (Word × Word) := none
  zero : Option Bool := none
  input : Option (Word × Word) := none

def State.set (s : State) (d : Nat) (v : Word) : State :=
  {s with r := fun i => if i == d then v else s.r i}

-- Arbitrary values at every register outside the explicit contract.
def resume (c : Convention) (s : State) (ret : Word) (other : Regs) : State :=
  {r := fun i => if i == c.result then ret else if c.preserved i then s.r i else other i
   input := some (s.r c.ptr,s.r c.len)}

inductive Action where
  | exit (pc : Nat)
  | read (pc : Nat) (address : Word)
  deriving DecidableEq

abbrev Answer := Option ((Word × Word) × Action)

def stop (s : State) (action : Action) : Answer :=
  s.input.map (fun actual => (actual,action))

-- @ref LLP 0049.017.014#frozen-counter-trial
-- The same graph interpreter drives the single-call VM observations
-- and graphs with multiple private calls and an explicit return.
def low (w : Word) : Word := (w.setWidth 32).setWidth 64

-- Contiguous, non-wrapping, full-element logical immediates only.
-- No replication. W operations use a 32-bit element, X use 64.
def maskValue (width w : Nat) : Option Nat := do
  let count := (w / 1024 % 64) + 1
  let start := (width - (w / 65536 % width)) % width
  guard (count < width && start + count ≤ width)
  return (2^count-1)*2^start

def extended (pc w : Nat) : Option Op := do
  if let some op := decode pc w then return op
  guard (w < 2^32 && pc % 4 == 0)
  if w &&& 0xff00001f == 0x54000000 then return .eq (condTarget pc w)
  if w &&& 0xffc0001f == 0x7200001f && base w != 31 then
    return .testMask (base w) (← maskValue 32 w)
  if w &&& 0xffc00000 == 0x92400000 && base w != 31 && dst w != 31 then
    return .andMask (dst w) (base w) (← maskValue 64 w)
  if w / 0x4000000 == 0x05 then return .jump (branch pc w)
  if w &&& 0xff00001f == 0x54000003 then return .lo (condTarget pc w)
  if w &&& 0xff00001f == 0x54000008 then return .hi (condTarget pc w)
  if w &&& 0xfffffc1f == 0xd65f0000 && base w != 31 then return .ret (base w)
  if w &&& 0xffe0fc1f == 0x6b00001f && base w != 31 && src w != 31 then
    return .cmpW (base w) (src w)
  guard (dst w != 31)
  if w &&& 0xffe0fc00 == 0x1a803000 then return .selectLoW (dst w) (base w) (src w)
  if w &&& 0xffe0ffe0 == 0x2a0003e0 && src w != 31 then return .copyW (dst w) (src w)
  if w &&& 0xffe00000 == 0x52800000 || w &&& 0xffe00000 == 0xd2800000 then
    return .imm (dst w) (w / 32 % 65536)
  guard (base w != 31)
  if w &&& 0xffc00000 == 0x91000000 then return .addImm (dst w) (base w) (w / 1024 % 4096)
  if w &&& 0xffc00000 == 0x11000000 then return .add32 (dst w) (base w) (w / 1024 % 4096)
  guard (src w != 31)
  if w &&& 0xffe0fc00 == 0xb8607800 then return .loadX32 (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0xb8605800 then return .load32 (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0xb8205800 then return .store32 (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0x4b000000 then return .subW (dst w) (base w) (src w)
  if w &&& 0xffe0fc00 == 0x8b204800 then return .addIndex (dst w) (base w) (src w)
  none

structure Policy (σ α : Type) where
  fetch : Nat → Nat → Option Op
  call : Int → Word → State → σ → Option (State × σ)
  obs : State → σ → Action → Option α := fun _ _ _ => none
  done : State → σ → Word → Option α := fun _ _ _ => none
  exits : List Nat := []
  canStop : σ → Bool := fun _ => true
  load : Word → σ → Option (Word × σ) := fun _ _ => none
  store : Word → Word → σ → Option σ := fun _ _ _ => none

def execute {σ α : Type} (code : Code) (p : Policy σ α) :
    Nat → Int → State → σ → Option α
  | 0, _, _, _ => none
  | n+1, pc, s, log =>
    if pc < 0 then none else
    if p.exits.contains pc.toNat && p.canStop log then p.obs s log (.exit pc.toNat) else
    match (code.lookup pc.toNat).bind (p.fetch pc.toNat) with
    | none => none
    | some op =>
      let next := fun addr t => execute code p n addr t log
      match op with
      | .add d a b => next (pc+4) (s.set d (s.r a + s.r b))
      | .sub d a b => next (pc+4) (s.set d (s.r a - s.r b))
      | .copy d a => next (pc+4) (s.set d (s.r a))
      | .call dest =>
        match p.call dest (BitVec.ofNat 64 (pc+4).toNat) s log with
        | some (t,u) => execute code p n (pc+4) t u
        | none => none
      | .cmp a b => next (pc+4) {s with zero := none, flags := some (s.r a,s.r b)}
      | .cmpW a b => next (pc+4) {s with zero := none, flags := some (low (s.r a), low (s.r b))}
      | .andMask d a value =>
        next (pc+4) (s.set d (s.r a &&& BitVec.ofNat 64 value))
      | .testMask a value =>
        -- Expose Z only. No stale comparison may supply the carry.
        next (pc+4) {s with flags := none, zero := some ((s.r a &&& BitVec.ofNat 64 value) == 0)}
      | .eq dest =>
        match s.zero, s.flags with
        | some z, _ => if z then next dest s else next (pc+4) s
        | none, some (a,b) => if a = b then next dest s else next (pc+4) s
        | none, none => none
      | .ne dest =>
        match s.flags with
        | some (a,b) => if a = b then next (pc+4) s else next dest s
        | none => none
      | .hs dest =>
        match s.flags with
        | some (a,b) => if a < b then next (pc+4) s else next dest s
        | none => none
      | .lo dest =>
        match s.flags with
        | some (a,b) => if a < b then next dest s else next (pc+4) s
        | none => none
      | .selectLoW d i j =>
        match s.flags with
        | some (a,b) =>
          let read := fun k => if k == 31 then 0 else low (s.r k)
          next (pc+4) (s.set d (if a < b then read i else read j))
        | none => none
      | .hi dest =>
        match s.flags with
        | some (a,b) => if b < a then next dest s else next (pc+4) s
        | none => none
      | .byte a b => p.obs s log (.read pc.toNat (s.r a + s.r b))
      | .copyW d a => next (pc+4) (s.set d (low (s.r a)))
      | .subW d a b => next (pc+4) (s.set d (low (s.r a - s.r b)))
      | .addIndex d a b => next (pc+4) (s.set d (s.r a + low (s.r b) * 4))
      | .addImm d a k => next (pc+4) (s.set d (s.r a + BitVec.ofNat 64 k))
      | .imm d k => next (pc+4) (s.set d (BitVec.ofNat 64 k))
      | .ret a => p.done s log (s.r a)
      | .jump dest => next dest s
      | .add32 d a k => next (pc+4) (s.set d (low (s.r a + BitVec.ofNat 64 k)))
      | .loadX32 d a i =>
        match p.load (s.r a + s.r i * 4) log with
        | none => none
        | some (w,u) => execute code p n (pc+4) (s.set d (low w)) u
      | .load32 d a i =>
        match p.load (s.r a + low (s.r i) * 4) log with
        | none => none
        | some (w,u) => execute code p n (pc+4) (s.set d (low w)) u
      | .store32 d a i =>
        match p.store (s.r a + low (s.r i) * 4) (low (s.r d)) log with
        | none => none
        | some u => execute code p n (pc+4) s u

def run (code : Code) (exits : List Nat) (c : Convention) (ret : Word) (other : Regs)
    (fuel : Nat) (pc : Int) (s : State) : Answer :=
  let p : Policy Unit ((Word × Word) × Action) := {
    fetch := decode
    exits := exits
    obs := fun t _ => stop t
    call := fun dest _ t _ =>
      if dest == (c.target : Int) && t.input.isNone then some (resume c t ret other,())
      else none }
  execute code p fuel pc s ()

-- A client can choose any three destinations and register projection.
-- The cut law is deliberately separate from the instruction interpreter.
def choice (base total cursor result : Word) (full load bad : Nat) : Answer :=
  let p := base + cursor
  let n := total - cursor
  if result = n then some ((p,n), .exit full) else
  if result < n then some ((p,n), .read load (p+result)) else
  some ((p,n), .exit bad)

-- Reuse the cut law without unfolding any provider. A short read lands
-- exactly inside the original byte interval, without modular wraparound.
theorem inside {base total cursor result : Word} {full load bad : Nat} {obs : Answer}
    (law : obs = choice base total cursor result full load bad)
    (valid : cursor ≤ total) (fit : base.toNat + total.toNat ≤ 2^64)
    {args : Word × Word} {pc : Nat} {addr : Word}
    (read : obs = some (args,.read pc addr)) :
    pc = load ∧ addr.toNat = base.toNat + cursor.toNat + result.toNat ∧
    base.toNat ≤ addr.toNat ∧ addr.toNat < base.toNat + total.toNat := by
  rw [law] at read
  unfold choice at read
  dsimp only at read
  split at read
  · cases read
  split at read
  · rename_i short
    rw [BitVec.lt_def, BitVec.toNat_sub_of_le valid] at short
    cases read
    rw [BitVec.toNat_add, BitVec.toNat_add, Nat.mod_eq_of_lt
      (show base.toNat + cursor.toNat < 2^64 by omega),
      Nat.mod_eq_of_lt (show base.toNat + cursor.toNat + result.toNat < 2^64 by omega)]
    omega
  · cases read

-- Known instruction and refusal boundaries.
example : extended 0 0x7200083f = some (.testMask 1 7) := by decide
example : extended 0 0x927d7029 = some (.andMask 9 1 0xfffffff8) := by decide
example : extended 0 0x927dfc29 = none := by decide
example : extended 0 0x927df429 = none := by decide
example : decode 8 0x54ffffc1 = some (.ne 0) := by decide
example : decode 8 0x97fffffe = some (.call 0) := by decide
-- This demand stops before the signed load. Discarding the destination
-- preserves the observed address, even though it loses the value.
example : decode 8 0x38e86ae9 = decode 8 0x38e86aff := by decide
example : decode 8 0x38e86aff = some (.byte 23 8) := by decide

private def trial (code : Code) (n : Nat) :=
  run code [12] ⟨16,0,1,0,fun _ => false⟩ 0 (fun _ => 0) n 0 { r := fun _ => 0 }

-- CMP before BL cannot supply flags at the return site.
example : trial [(0,0xeb01001f),(4,0x94000003),(8,0x54000021)] 4 = none := by decide
example : trial [(0,0x94000004),(4,0x94000003),(8,0x38e86ae9)] 4 = none := by decide
example : trial [(0,0x94000004)] 4 = none := by decide
example : trial [(0,0x94000004),(4,0x38e86ae9)] 1 = none := by decide

-- Boundary cases for the client interpretation.
example : choice 9 3 3 0 1 2 3 = some ((12,0),.exit 1) := by decide +kernel
example : choice 9 3 2 1 1 2 3 = some ((11,1),.exit 1) := by decide +kernel
example : choice 9 3 2 0 1 2 3 = some ((11,1),.read 2 11) := by decide +kernel
example : choice 9 3 2 0xffffffffffffffff 1 2 3 = some ((11,1),.exit 3) := by decide +kernel
example : choice 0xffffffffffffffff 1 0 0 1 2 3 =
    some ((0xffffffffffffffff,1),.read 2 0xffffffffffffffff) := by decide +kernel
-- Without the hypotheses, concrete reads really can wrap or overrun.
example : choice 0xffffffffffffffff 2 0 1 1 2 3 =
    some ((0xffffffffffffffff,2),.read 2 0) := by decide +kernel
example : choice 9 2 3 0 1 2 3 =
    some ((12,0xffffffffffffffff),.read 2 12) := by decide +kernel

end Route
