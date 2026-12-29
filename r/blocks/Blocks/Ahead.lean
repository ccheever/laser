/-!
# Many turns of a plain loop at once, without anybody writing a block

LLP 0068.007. The compiler does this for every loop that fits, and no solver is asked: what is proved here holds for all of them.

**The proof doesn't know what `+` is.** A turn is a list of steps, and what they work out are operations of C that give something for two
arguments. Whatever that is, `F`, the two sides do the same. So a new operation needs no new proof, and nothing about it is said twice.
A value is a number: a word without a sign is itself, and anything else has some number of its own.

**This file is trusted**, as far as `turns` says what a turn does and `ahead` what the C in `AheadC.lean` does. `AheadProof.lean` has the proof.
-/
namespace Ahead

/-- What the operations of C give. -/
abbrev Ops := String → Nat → Nat → Nat

inductive Ex
  | lit (v : Nat)
  | var (x : Nat)                                         -- what is there from before the loop, and may change in a turn
  | tmp (x : Nat)                                         -- what this turn has worked out
  | turn                                                  -- the `i` of the loop
  | low (w : Nat) (a : Ex)                                -- the lowest `w` bits
  | pick (c a b : Ex)                                     -- `b` if `c` is 0, or else `a`
  | op (w : Nat) (text : String) (a b : Ex)                -- `w` is only for the C: how many bits it gives, or 0 if that is no word without a sign

/-- Leaving a loop is one thing here, whether a check stops the program or a `return` or `break` is on the way. The loop as it was written does that. -/
inductive Step
  | tmp (x : Nat) (e : Ex)
  | load (x p : Nat) (off : Int)                          -- element `i + off` of piece `p`. The loop is left if there is none
  | stop (w : Nat) (c : Ex)                               -- the loop is left unless the lowest `w` bits of `c` are all 0
  | set (x : Nat) (e : Ex)
  | add (x w v : Nat) (e : Ex)                            -- the loop is left if the sum has more than `w` bits. A block adds up with `v` bits
  | store (p : Nat) (off : Int) (e : Ex)

/-- The variables, and the pieces of memory. No piece that a turn writes to overlaps with another one. -/
structure St where
  var : Nat → Nat
  mem : Nat → Nat → Nat
  gone : Bool                                             -- has the loop been left?

def put (f : Nat → α) (x : Nat) (v : α) (y : Nat) : α := if y = x then v else f y

variable (F : Ops) (len : Nat → Nat)

def Ex.eval (i : Nat) (var tmp : Nat → Nat) : Ex → Nat
  | lit v => v
  | .var x => var x
  | .tmp x => tmp x
  | turn => i
  | low w a => a.eval i var tmp % 2 ^ w
  | pick c a b => if c.eval i var tmp = 0 then b.eval i var tmp else a.eval i var tmp
  | op _ text a b => F text (a.eval i var tmp) (b.eval i var tmp)

/-- Is there an element `i + off`? -/
def there (p i : Nat) (off : Int) : Bool := 0 ≤ i + off ∧ i + off < len p

/-- One step of turn `i`. Without `look` nobody asks if an element is there. -/
def Step.run (look : Bool) (i : Nat) (σ : St) (t : Nat → Nat) : Step → St × (Nat → Nat)
  | tmp x e => (σ, put t x (e.eval F i σ.var t))
  | load x p off => if look && !there len p i off then ({ σ with gone := true }, t) else (σ, put t x (σ.mem p (i + off).toNat))
  | stop w c => if c.eval F i σ.var t % 2 ^ w = 0 then (σ, t) else ({ σ with gone := true }, t)
  | set x e => ({ σ with var := put σ.var x (e.eval F i σ.var t) }, t)
  | add x w _ e => if σ.var x + e.eval F i σ.var t < 2 ^ w then ({ σ with var := put σ.var x (σ.var x + e.eval F i σ.var t) }, t) else ({ σ with gone := true }, t)
  | store p off e =>
    if look && !there len p i off then ({ σ with gone := true }, t) else ({ σ with mem := put σ.mem p (put (σ.mem p) (i + off).toNat (e.eval F i σ.var t)) }, t)

def steps (look : Bool) (i : Nat) : List Step → St → (Nat → Nat) → St
  | [], σ, _ => σ
  | s :: r, σ, t => if σ.gone then σ else let (σ', t') := s.run F len look i σ t; steps look i r σ' t'

/-- `n` turns from `i` on. **With `look` this is the loop as it was written.** A turn starts with nothing worked out. -/
def turns (look : Bool) (body : List Step) : (n i : Nat) → St → St
  | 0, _, σ => σ
  | n + 1, i, σ => if σ.gone then σ else turns look body n (i + 1) (steps F len look i body σ fun _ => 0)

/-! ## A block of `k` turns

Nothing in it stops. What would have left the loop raises a flag, and what would have been written is kept aside, where loads don't see it.
A sum has a part of its own, which begins at 0. In the end it all counts, or nothing does. -/

structure Aside where
  var : Nat → Nat
  part : Nat → Nat
  mem : Nat → Nat → Nat
  flag : Bool

def Step.aside (i : Nat) (σ : St) (q : Aside) (t : Nat → Nat) : Step → Aside × (Nat → Nat)
  | tmp x e => (q, put t x (e.eval F i q.var t))
  | load x p off => (q, put t x (σ.mem p (i + off).toNat))
  | stop w c => ({ q with flag := q.flag || c.eval F i q.var t % 2 ^ w != 0 }, t)
  | set x e => ({ q with var := put q.var x (e.eval F i q.var t) }, t)
  | add x _ v e => ({ q with part := put q.part x ((q.part x + e.eval F i q.var t) % 2 ^ v) }, t)
  | store p off e => ({ q with mem := put q.mem p (put (q.mem p) (i + off).toNat (e.eval F i q.var t)) }, t)

def asideSteps (i : Nat) (σ : St) : List Step → Aside → (Nat → Nat) → Aside
  | [], q, _ => q
  | s :: r, q, t => let (q', t') := s.aside F i σ q t; asideSteps i σ r q' t'

def asideTurns (σ : St) (body : List Step) : (n i : Nat) → Aside → Aside
  | 0, _, q => q
  | n + 1, i, q => asideTurns σ body n (i + 1) (asideSteps F i σ body q fun _ => 0)

/-- What a turn adds to, how many bits that has, and how many its part has. -/
def Step.sum : Step → Option (Nat × Nat × Nat)
  | add x w v _ => some (x, w, v)
  | _ => none

def block (k : Nat) (body : List Step) (i : Nat) (σ : St) : Option St :=
  let q := asideTurns F σ body k i ⟨σ.var, fun _ => 0, σ.mem, false⟩
  let sums := body.filterMap Step.sum
  if q.flag || sums.any (fun (x, w, _) => 2 ^ w ≤ σ.var x + q.part x) then none
  else some { σ with var := fun x => if sums.any (·.1 = x) then σ.var x + q.part x else q.var x, mem := q.mem }

/-! ## All of it -/

/-- Blocks of `k` turns, at most `m` of them, while there are so many of the `n` turns left. Gives if a flag was up, and where it got to. -/
def rounds (k : Nat) (body : List Step) : (m n i : Nat) → St → Bool × Nat × St
  | 0, _, i, σ => (false, i, σ)
  | m + 1, n, i, σ => if n < k then (false, i, σ) else match block F k body i σ with
    | some τ => rounds k body m (n - k) (i + k) τ
    | none => (true, i, σ)

/-- One size after the other. A size stands for one block, or for as many as there are turns for. If a flag is up after a single block, that is the end. -/
def sizes (body : List Step) (last : Nat) : List (Nat × Bool) → (i : Nat) → St → Nat × St
  | [], i, σ => (i, σ)
  | (k, once) :: r, i, σ =>
    let (up, i, σ) := rounds F k body (if once then 1 else last - i) (last - i) i σ
    if up && once then (i, σ) else sizes body last r i σ

/-- Where a step looks at memory. -/
def Step.place : Step → Option (Nat × Int)
  | load _ p off | store p off _ => some (p, off)
  | _ => none

/-- Up to which turn all that is looked at is there. -/
def room (body : List Step) (i : Nat) (last : Int) : Int :=
  body.foldl (fun e s => match s.place with | some (p, off) => if (i : Int) + off < 0 then i else min e (len p - off) | none => e) last

/-- Is there nothing in a turn that could leave the loop, if all that it looks at is there? -/
def calm (body : List Step) : Bool := body.all fun | .stop .. | .add .. => false | _ => true

/-- **This is what runs** before the loop as it was written: as many of the turns from `i` to `last - 1` as it can do. It gives the turn from which
that one has to go on. -/
def ahead (body : List Step) (ks : List (Nat × Bool)) (last i : Nat) (σ : St) : Nat × St :=
  let last := (room len body i last).toNat
  if calm body then (max i last, turns F len false body (last - i) i σ) else sizes F body last ks i σ

/-! ## For which loops is that right? -/

/-- No value of this is larger, if that can be seen. -/
def Ex.most : Ex → Option Nat
  | lit v => some v
  | low w a => some (match a.most with | some m => min m (2 ^ w - 1) | none => 2 ^ w - 1)
  | pick _ a b => match a.most, b.most with | some m, some n => some (max m n) | _, _ => none
  | _ => none

def Ex.reads (x : Nat) : Ex → Bool
  | .var y => x = y
  | low _ a => a.reads x
  | pick c a b => c.reads x || a.reads x || b.reads x
  | op _ _ a b => a.reads x || b.reads x
  | _ => false

/-- Does this step read variable `x`, or set it? -/
def Step.touches (x : Nat) : Step → Bool
  | tmp _ e | stop _ e | add _ _ _ e | store _ _ e => e.reads x
  | set y e => x = y || e.reads x
  | load .. => false

/-- How much a turn adds to `x` at most. -/
def much (x : Nat) : List Step → Nat
  | [] => 0
  | .add y _ _ e :: r => (if y = x then e.most.getD 0 else 0) + much x r
  | _ :: r => much x r

/-- A load that comes after a store, or that looks at a place where an earlier turn has written, would miss what is there. `seen` are the pieces
that this turn has written to already. -/
def ordered (body : List Step) : List Step → (seen : List Nat) → Bool
  | [], _ => true
  | .load _ p off :: r, seen => !seen.contains p && body.all (fun | .store q o _ => q ≠ p ∨ o ≤ off | _ => true) && ordered body r seen
  | .store p _ _ :: r, seen => !seen.contains p && ordered body r (p :: seen)
  | _ :: r, seen => ordered body r seen

/-- Nobody reads a sum in the loop, it is always counted in the same way, and its part has room for what `k` turns may add. -/
def summed (body : List Step) (k : Nat) : Bool :=
  body.all fun
    | .add x w v e => e.most.isSome && body.all (fun s => !s.touches x && match s.sum with | some (y, w', v') => x ≠ y ∨ w = w' ∧ v = v' | none => true) && k * much x body < 2 ^ v
    | _ => true

/-- **What has to be true before the C is printed.** -/
def takes (body : List Step) (ks : List (Nat × Bool)) : Bool := ordered body body [] && ks.all fun (k, _) => 0 < k && summed body k

/-- What is proved: whatever the operations do, whatever is in memory, and wherever the loop begins, `ahead` never leaves the loop itself, and if the loop as it
was written goes on from where `ahead` got to, that is as if there had been nothing before it. -/
def Claim : Prop :=
  ∀ (F : Ops) (len : Nat → Nat) (body : List Step) (ks : List (Nat × Bool)) (last i : Nat) (σ : St), takes body ks = true → i ≤ last → σ.gone = false →
    let (i', τ) := ahead F len body ks last i σ
    i ≤ i' ∧ i' ≤ last ∧ τ.gone = false ∧ turns F len true body (last - i') i' τ = turns F len true body (last - i) i σ

end Ahead
