import Blocks.Core
/-!
# Blocks that keep something in registers

LLP 0068.010. Machine code of the author stands for a block, and what it adds up stays in registers from one block to the next, in any form
that the author likes: 64 counters of 8 bits for one number. So there is code before the first block, `enter`, and code after the last one,
`leave`, which gives the variables of the loop their values.

**This file is trusted**, like `Core.lean`: what runs is what is written here. Registers are values of a turn (`Tmp`) that outlive it.
-/
namespace Blocks

/-- One step after the other, until one of them returns or stops. Like `steps`, but what was worked out is there at the end. -/
def runs (i : Nat) : List (Step Γ) → St Γ × Tmp Γ → St Γ × Tmp Γ
  | [], x => x
  | s :: r, x => if x.1.out = .go then runs i r (s.run i x.1 x.2) else x

structure Kept (Γ : Sig) where
  k : Nat                                                            -- so many turns in a block
  most : Nat                                                         -- so many blocks in a row, then `leave` and `enter` again
  base : Nat                                                         -- the registers are `base ..+ count`, and the last one of these is
  count : Nat                                                        -- no real one: it counts the blocks since `enter`
  reach : List (Nat × Nat)                                           -- of piece `p` the elements `i ..+ r` have to be there for a block
  enter : List (Step Γ)
  block : List (Step Γ)
  leave : List (Step Γ)

/-- Only registers outlive a block. -/
def Kept.hold (a : Kept Γ) (t : Tmp Γ) : Tmp Γ := fun x l => if a.base ≤ x ∧ x < a.base + a.count ∧ l < 16 then t x l else 0

/-- At most `m` blocks from `i` on: how many went to their end, and where that led. -/
def Kept.spin (a : Kept Γ) : (m i : Nat) → St Γ → Tmp Γ → Nat × St Γ × Tmp Γ
  | 0, _, σ, t => (0, σ, t)
  | m + 1, i, σ, t =>
    let x := runs i a.block (σ, a.hold t)
    if x.1.out = .go then let y := a.spin m (i + a.k) x.1 x.2; (y.1 + 1, y.2) else (0, x)

/-- The variables get their values, as they are before turn `i`. Whoever gave up goes on from here. -/
def Kept.out (a : Kept Γ) (i : Nat) (σ : St Γ) (t : Tmp Γ) : St Γ := (runs i a.leave ({ σ with out := .go }, a.hold t)).1

/-- The number of blocks that may run in a row before turn `i`, if `n` turns are left. -/
def Kept.room (a : Kept Γ) (len : Nat → Nat) (n i : Nat) : Nat :=
  a.reach.foldl (fun m x => min m (if i + x.2 ≤ len x.1 then (len x.1 - i - x.2) / a.k + 1 else 0)) (min a.most (n / a.k))

/-- All of the loop. `junk` is what is in the registers before `enter`: anything. Where a block gives up, `rest` does its turns, and what is
left in the end `fin` does. -/
def kept (a : Kept Γ) (junk : Nat → Tmp Γ) (rest fin : Does Γ) (n i : Nat) (σ : St Γ) : St Γ :=
  if σ.out ≠ .go then σ
  else if _h : 0 < a.k ∧ 0 < a.room σ.len n i ∧ a.room σ.len n i * a.k ≤ n then
    let x := runs i a.enter (σ, a.hold (junk i))
    if x.1.out = .go then
      let y := a.spin (a.room σ.len n i) i x.1 x.2
      let j := i + y.1 * a.k
      match y.2.1.out with
      | .ret _ => y.2.1
      | .go => kept a junk rest fin (n - a.room σ.len n i * a.k) j (a.out j y.2.1 y.2.2)
      | .stop _ => kept a junk rest fin (n - (y.1 * a.k + a.k)) (j + a.k) (rest a.k j (a.out j y.2.1 y.2.2))
    else fin n i { x.1 with out := .go }
  else fin n i σ
termination_by n
decreasing_by
  all_goals
    have := Nat.mul_le_mul_right a.k _h.2.1
    omega

/-- One block by itself, for the end of a loop that carries nothing: it may start early. -/
def Kept.one (a : Kept Γ) (junk : Nat → Tmp Γ) : Block Γ := fun i σ =>
  if a.room σ.len a.k i = 0 then { σ with out := .stop 0 }
  else
    let x := runs i a.enter (σ, a.hold (junk i))
    if x.1.out = .go then
      let y := runs i a.block (x.1, a.hold x.2)
      match y.1.out with
      | .ret _ => y.1
      | .go => a.out (i + a.k) y.1 y.2
      | .stop _ => { a.out i y.1 y.2 with out := .stop 0 }
    else { x.1 with out := .stop 0 }

end Blocks
