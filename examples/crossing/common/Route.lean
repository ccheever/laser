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

-- Fail closed at an unknown operation, a missing comparison, a second
-- call, an unexpected target, a missing successor or exhausted fuel.
def run (code : Code) (exits : List Nat) (c : Convention) (ret : Word) (other : Regs) :
    Nat → Int → State → Answer
  | 0, _, _ => none
  | n+1, pc, s =>
    if pc < 0 then none else
    if exits.contains pc.toNat then stop s (.exit pc.toNat) else
    match (code.lookup pc.toNat).bind (decode pc.toNat) with
    | none => none
    | some op =>
      let next := run code exits c ret other n
      match op with
      | .add d a b => next (pc+4) (s.set d (s.r a + s.r b))
      | .sub d a b => next (pc+4) (s.set d (s.r a - s.r b))
      | .copy d a => next (pc+4) (s.set d (s.r a))
      | .call dest =>
        if dest == (c.target : Int) && s.input.isNone then
          next (pc+4) (resume c s ret other)
        else none
      | .cmp a b => next (pc+4) { s with flags := some (s.r a,s.r b) }
      | .ne dest =>
        match s.flags with
        | some (a,b) => if a = b then next (pc+4) s else next dest s
        | none => none
      | .hs dest =>
        match s.flags with
        | some (a,b) => if a < b then next (pc+4) s else next dest s
        | none => none
      | .byte a b => stop s (.read pc.toNat (s.r a + s.r b))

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
