/-!
# The core: what a loop with a block means

LLP 0068.000. A loop is `for i in lo..<hi`, with a body for one turn. A block stands for `k` turns at once. Both are lists of the
same steps. **This file is trusted:** the C that runs is printed from these steps, and has to do what is written here.

A vector is a function from the number of a lane to a word. A word that is not in a vector is the same in every lane.
-/
namespace Blocks

/-- How many bits there are in each variable, in each value that a turn makes, in the elements of each piece of memory, and in
what the function returns. -/
structure Sig where
  var : Nat → Nat
  tmp : Nat → Nat
  mem : Nat → Nat
  ret : Nat

/-- A turn goes on, or has returned something from the function, or has stopped the program. A block that stops gives up. -/
inductive Out (w : Nat)
  | go
  | ret (value : BitVec w)
  | stop (place : Nat)
  deriving DecidableEq

/-- What outlives a turn: the variables from before the loop, and the memory. No two pieces overlap, unless both are only read: then a block
may not change them either, see `Read.strays`. -/
structure St (Γ : Sig) where
  var : (x : Nat) → BitVec (Γ.var x)
  mem : (p : Nat) → Nat → BitVec (Γ.mem p)
  len : Nat → Nat
  out : Out Γ.ret

/-- What a turn has worked out so far, each in lanes. Nothing of it is left for the next turn. -/
abbrev Tmp (Γ : Sig) := (x : Nat) → Nat → BitVec (Γ.tmp x)

inductive Op | add | sub | mul | and | or | xor
  deriving DecidableEq, Repr

inductive Ex (Γ : Sig) : Nat → Type
  | lit (v : BitVec w) : Ex Γ w
  | var (x : Nat) : Ex Γ (Γ.var x)
  | tmp (x : Nat) : Ex Γ (Γ.tmp x)
  | turn : Ex Γ 64                                                    -- the `i` of the loop
  | len (p : Nat) : Ex Γ 64
  | bin (o : Op) (a b : Ex Γ w) : Ex Γ w                              -- all of them wrap
  | eq (a b : Ex Γ w) : Ex Γ 1
  | lt (a b : Ex Γ w) : Ex Γ 1                                        -- without a sign
  | pick (c : Ex Γ 1) (a b : Ex Γ w) : Ex Γ w                         -- `a if c else b`
  | cut (start v : Nat) (a : Ex Γ w) : Ex Γ v                         -- `v` bits from `start` on, and 0 behind the end: also widens
  | join (a : Ex Γ w) : Ex Γ (w + w)                                  -- two neighbours become one lane, the first one below
  | half (v : Nat) (a : Ex Γ (v + v)) : Ex Γ v                        -- and back
  | cat (a : Ex Γ v) (b : Ex Γ w) : Ex Γ (v + w)                      -- `a` above `b`
  | mix (n : Nat) (t : List Nat) (a b : Ex Γ w) : Ex Γ w              -- lane `j` is lane `t[j]` of `a`, and from `n` on those of `b`
  | any (n : Nat) (a : Ex Γ 1) : Ex Γ 1                               -- of the first `n` lanes
  | sum (n : Nat) (a : Ex Γ w) : Ex Γ w                               -- wraps
  | first (n : Nat) (v : Nat) (a : Ex Γ 1) : Ex Γ v                   -- the number of the first lane that is set, or `n`

def Op.on (o : Op) (a b : BitVec w) : BitVec w :=
  match o with
  | .add => a + b | .sub => a - b | .mul => a * b | .and => a &&& b | .or => a ||| b | .xor => a ^^^ b

def anyOf (f : Nat → BitVec 1) : Nat → BitVec 1
  | 0 => 0#1
  | n + 1 => anyOf f n ||| f n

def sumOf (f : Nat → BitVec w) : Nat → BitVec w
  | 0 => 0#w
  | n + 1 => sumOf f n + f n

/-- Looks at `n` lanes from `at` on. -/
def firstOf (v : Nat) (f : Nat → BitVec 1) : (n : Nat) → (at' : Nat) → BitVec v
  | 0, a => BitVec.ofNat v a
  | n + 1, a => if f a = 1#1 then BitVec.ofNat v a else firstOf v f n (a + 1)

/-- The value of an expression in each lane, in turn `i`. -/
def Ex.eval (i : Nat) (σ : St Γ) (t : Tmp Γ) : Ex Γ w → Nat → BitVec w
  | .lit v, _ => v
  | .var x, _ => σ.var x
  | .tmp x, j => t x j
  | .turn, _ => BitVec.ofNat 64 i
  | .len p, _ => BitVec.ofNat 64 (σ.len p)
  | .bin o a b, j => o.on (a.eval i σ t j) (b.eval i σ t j)
  | .eq a b, j => BitVec.ofBool (a.eval i σ t j == b.eval i σ t j)
  | .lt a b, j => BitVec.ofBool ((a.eval i σ t j).ult (b.eval i σ t j))
  | .pick c a b, j => if c.eval i σ t j = 1#1 then a.eval i σ t j else b.eval i σ t j
  | .cut s v a, j => (a.eval i σ t j).extractLsb' s v
  | .join a, j => a.eval i σ t (2 * j + 1) ++ a.eval i σ t (2 * j)
  | .half v a, j => (a.eval i σ t (j / 2)).extractLsb' (j % 2 * v) v
  | .cat a b, j => a.eval i σ t j ++ b.eval i σ t j
  | .mix n m a b, j => if m.getD j 0 < n then a.eval i σ t (m.getD j 0) else b.eval i σ t (m.getD j 0 - n)
  | .any n a, _ => anyOf (a.eval i σ t) n
  | .sum n a, _ => sumOf (a.eval i σ t) n
  | .first n v a, _ => firstOf v (a.eval i σ t) n 0

/-- Steps with an `on` do something only where that is 1. `at'` says where the program stops, for its message. Memory is only
reached at a fixed distance from `i`. -/
inductive Step (Γ : Sig)
  | tmp (x n : Nat) (e : Ex Γ (Γ.tmp x))                                              -- `n` lanes
  | load (on : Ex Γ 1) (at' : Nat) (x n p off : Nat) (h : Γ.mem p = Γ.tmp x)          -- the elements `i + off ..+ n`, or it stops
  | need (on : Ex Γ 1) (at' : Nat) (c : Ex Γ 1)                                       -- or it stops
  | set (on : Ex Γ 1) (x : Nat) (e : Ex Γ (Γ.var x))
  | store (on : Ex Γ 1) (at' : Nat) (p n off : Nat) (e : Ex Γ (Γ.mem p))              -- the elements `i + off ..+ n`, or it stops
  | ret (on : Ex Γ 1) (e : Ex Γ Γ.ret)

def put {β : Nat → Type} (f : (x : Nat) → β x) (x : Nat) (v : β x) (y : Nat) : β y :=
  if h : x = y then h ▸ v else f y

/-- `n` lanes as a table, so that they are worked out once when Lean runs this. The others are 0. -/
def upTo (n : Nat) (f : Nat → BitVec w) : Array (BitVec w) := Array.ofFn fun j : Fin n => f j

def Step.run (i : Nat) (σ : St Γ) (t : Tmp Γ) : Step Γ → St Γ × Tmp Γ
  | .tmp x n e => let v := upTo n (e.eval i σ t); (σ, put t x (v.getD · 0))
  | .load on l x n p off h =>
    if on.eval i σ t 0 = 1#1 then
      if i + off + n ≤ σ.len p then let v := upTo n fun j => h ▸ σ.mem p (i + off + j); (σ, put t x (v.getD · 0))
      else ({ σ with out := .stop l }, t)
    else (σ, put t x fun _ => 0)
  | .need on l c => if on.eval i σ t 0 = 1#1 ∧ c.eval i σ t 0 ≠ 1#1 then ({ σ with out := .stop l }, t) else (σ, t)
  | .set on x e => if on.eval i σ t 0 = 1#1 then ({ σ with var := put σ.var x (e.eval i σ t 0) }, t) else (σ, t)
  | .store on l p n off e =>
    if on.eval i σ t 0 = 1#1 then
      if i + off + n ≤ σ.len p then
        ({ σ with mem := put σ.mem p fun a => if i + off ≤ a ∧ a < i + off + n then e.eval i σ t (a - (i + off)) else σ.mem p a }, t)
      else ({ σ with out := .stop l }, t)
    else (σ, t)
  | .ret on e => if on.eval i σ t 0 = 1#1 then ({ σ with out := .ret (e.eval i σ t 0) }, t) else (σ, t)

/-- One step after the other, until one of them returns or stops. -/
def steps (i : Nat) : List (Step Γ) → St Γ → Tmp Γ → St Γ
  | [], σ, _ => σ
  | s :: r, σ, t => if σ.out = .go then let (σ', t') := s.run i σ t; steps i r σ' t' else σ

/-- A turn, or a block, starts with nothing worked out. -/
def once (i : Nat) (b : List (Step Γ)) (σ : St Γ) : St Γ := steps i b σ fun _ _ => 0

/-- `n` turns from `i` on. **This is the plain loop.** -/
def turns (body : List (Step Γ)) : (n i : Nat) → St Γ → St Γ
  | 0, _, σ => σ
  | n + 1, i, σ => if σ.out = .go then turns body n (i + 1) (once i body σ) else σ

/-! ## Loops with blocks -/

/-- Something that does `n` turns from `i` on, as `turns body` does. -/
abbrev Does (Γ : Sig) := (n i : Nat) → St Γ → St Γ

/-- Something that does a fixed number of turns from `i` on at once, or stops, which means that it gives up. -/
abbrev Block (Γ : Sig) := (i : Nat) → St Γ → St Γ

/-- While `k` turns are left it tries a block. Where that gives up, `rest` does these `k` turns, from the memory and variables **that the
block left behind**. In the end `rest` does what is left. -/
def blocks (k : Nat) (b : Block Γ) (rest : Does Γ) (n i : Nat) (σ : St Γ) : St Γ :=
  if σ.out ≠ .go then σ
  else if _h : 0 < k ∧ k ≤ n then
    let τ := b i σ
    match τ.out with
    | .go => blocks k b rest (n - k) (i + k) τ
    | .ret _ => τ
    | .stop _ => blocks k b rest (n - k) (i + k) (rest k i { τ with out := .go })
  else rest n i σ
termination_by n
decreasing_by all_goals omega

/-- For the end of a loop from `lo` on that writes nothing and carries nothing. If at most `k` turns are left, but there were `k`: one more
block, which starts early and looks at some turns again. -/
def last (lo k : Nat) (b : Block Γ) (rest : Does Γ) (n i : Nat) (σ : St Γ) : St Γ :=
  if σ.out ≠ .go then σ
  else if 0 < n ∧ n ≤ k ∧ lo + k ≤ i + n then
    let τ := b (i + n - k) σ
    match τ.out with
    | .stop _ => rest n i { τ with out := .go }
    | _ => τ
  else rest n i σ

/-! ## The compiler's own block

It runs the loop's body `k` times, and nothing in there can stop, return or write. What would have stopped or returned raises a flag.
What would have been written is kept aside, and **loads don't see it.** At the end it all counts, or nothing does. -/

structure Aside (Γ : Sig) where
  var : (x : Nat) → BitVec (Γ.var x)
  mem : (p : Nat) → Nat → BitVec (Γ.mem p)                           -- the C keeps only what is new in it
  flag : BitVec 1

/-- One step in turn `i`. `σ` is from before the block, but expressions see the new variables. A store always writes, so that the
C knows what is new: what was there before, if its `on` is 0. -/
def Step.aside (i : Nat) (σ : St Γ) (q : Aside Γ) (t : Tmp Γ) (s : Step Γ) : Aside Γ × Tmp Γ :=
  let now : St Γ := { σ with var := q.var }
  match s with
  | .tmp x n e => let v := upTo n (e.eval i now t); (q, put t x (v.getD · 0))
  | .load on _ x n p off h => let v := upTo n fun j => if on.eval i now t 0 = 1#1 then h ▸ σ.mem p (i + off + j) else 0; (q, put t x (v.getD · 0))
  | .need on _ c => ({ q with flag := q.flag ||| (on.eval i now t 0 &&& ~~~c.eval i now t 0) }, t)
  | .set on x e => ({ q with var := put q.var x (if on.eval i now t 0 = 1#1 then e.eval i now t 0 else q.var x) }, t)
  | .store on _ p n off e =>
    ({ q with mem := put q.mem p fun a =>
        if i + off ≤ a ∧ a < i + off + n then (if on.eval i now t 0 = 1#1 then e.eval i now t (a - (i + off)) else σ.mem p a) else q.mem p a }, t)
  | .ret on _ => ({ q with flag := q.flag ||| on.eval i now t 0 }, t)

def asideSteps (i : Nat) (σ : St Γ) : List (Step Γ) → Aside Γ → Tmp Γ → Aside Γ
  | [], q, _ => q
  | s :: r, q, t => let (q', t') := s.aside i σ q t; asideSteps i σ r q' t'

def asideTurns (σ : St Γ) (body : List (Step Γ)) : (n i : Nat) → Aside Γ → Aside Γ
  | 0, _, q => q
  | n + 1, i, q => asideTurns σ body n (i + 1) (asideSteps i σ body q fun _ _ => 0)

/-- All that `k` turns from `i` on could reach in memory is there. -/
def Step.within (k i : Nat) (len : Nat → Nat) : Step Γ → Bool
  | .load _ _ _ n p off _ | .store _ _ p n off _ => i + k + off + n ≤ len p + 1
  | _ => true

def many (k : Nat) (body : List (Step Γ)) : Block Γ := fun i σ =>
  if body.all (Step.within k i σ.len) then
    let q := asideTurns σ body k i ⟨σ.var, σ.mem, 0#1⟩
    if q.flag = 0#1 then { σ with var := q.var, mem := q.mem } else { σ with out := .stop 0 }
  else { σ with out := .stop 0 }

/-- Loads don't see what is kept aside, so none may ask for it. `new p` is how far behind `i` piece `p` may be new already. -/
def Step.follows (new : Nat → Nat) : Step Γ → Option (Nat → Nat)
  | .load _ _ _ _ p off _ => if new p ≤ off then some new else none
  | .store _ _ p n off _ => if new p ≤ off then some (put (β := fun _ => Nat) new p (off + n)) else none
  | _ => some new

def follow : List (Step Γ) → (Nat → Nat) → Option (Nat → Nat)
  | [], new => some new
  | s :: r, new => (s.follows new).bind (follow r)

/-- Where the first store into `p` begins. -/
def firstStore (p : Nat) : List (Step Γ) → Nat
  | .store _ _ q _ off _ :: r => if q = p then off else firstStore p r
  | _ :: r => firstStore p r
  | [] => 0

/-- Is the compiler's own block right for this body? Each piece has at most one store, of one element, and what is loaded from it is at the
same place or further on. -/
def takes {Γ : Sig} (body : List (Step Γ)) : Bool :=
  match follow body fun p => firstStore p body with
  | none => false
  | some new => body.all fun | .store _ _ p _ _ _ => new p ≤ firstStore p body + 1 | _ => true

/-! ## All of it -/

/-- A loop as it gets printed: blocks of these many turns, from the largest on, each written by the author or the compiler's own. -/
structure Loop (Γ : Sig) where
  body : List (Step Γ)
  first : Nat                                                        -- so many turns come first, one by one
  parts : List (Nat × Option (List (Step Γ)))
  early : Bool                                                       -- the last of these also does the end

def Loop.block (l : Loop Γ) : Nat × Option (List (Step Γ)) → Block Γ
  | (_, some b) => fun i => once i b
  | (k, none) => many k l.body

def Loop.end' (l : Loop Γ) (lo : Nat) : Does Γ :=
  match l.early, l.parts.getLast? with
  | true, some p => last lo p.1 (l.block p) (turns l.body)
  | _, _ => turns l.body

/-- `n` turns from `lo` on. **This is what runs.** -/
def Loop.run (l : Loop Γ) (n lo : Nat) (σ : St Γ) : St Γ :=
  let f := min l.first n
  l.parts.foldr (fun p rest => blocks p.1 (l.block p) rest) (l.end' lo) (n - f) (lo + f) (turns l.body f lo σ)

end Blocks
