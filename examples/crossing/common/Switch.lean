-- @ref LLP 0049.017.014#chunk-contracts
import Narrow

namespace FoldMask
open Wide
def word (a : Q) := moveD (shrink a)
end FoldMask

-- A boundary can hide intermediate state. Split straight runs at edges
-- and compare observable results, even when the two arms use different
-- registers. The segment equation still has to hold for every input.
namespace Switch
open Route Stream Wide ByteLeaf

theorem fork {α β : Type} {obs : α → β} {x y : Bool} {a b : Option α} {u v : β}
    (eq : x = y)
    (high : a.map obs = some u) (low : b.map obs = some v) :
    (if x then a else b).map obs = some (if y then u else v) := by
  subst y;split <;> assumption

-- Inverting the test and exchanging successors preserves the split.
theorem zero {α β : Type} {obs : α → β} {x y : Word} {a b : Option α} {u v : β}
    (eq : x = y)
    (high : b.map obs = some u) (low : a.map obs = some v) :
    (if (x == 0) != false then a else b).map obs =
      some (if (y == 0) != true then u else v) := by
  subst y
  cases z : x == 0
  · exact high
  · exact low

theorem via {α : Type} {obs : Cut → α} {want : α} {p : Text}
    {m : Journal.Memory} {s : State} {b : Bank} {pc : Nat}
    (next steps remaining : Nat)
    {f : Journal.Memory → State → Bank → State} {g : Journal.Memory → State → Bank → Bank}
    (eq : ∀ (m : Journal.Memory) (s : State) (b : Bank) n,
      Reach.run p m pc (n+steps) s b = Reach.run p m next n (f m s b) (g m s b))
    (rest : (Reach.run p m next remaining (f m s b) (g m s b)).map obs = some want) :
    (Reach.run p m pc (remaining+steps) s b).map obs = some want := by
  rw [eq];exact rest

-- Scanner-specific observation. Other clients can choose other projections.
def select {α} (b : Bank) (a c d e : α) :=
  if (FoldMask.word (b.q 0) == 0) != true then a else
  if (FoldMask.word (b.q 1) == 0) != true then c else
  if (FoldMask.word (b.q 2) == 0) != true then d else e

def observe (y : Cut) := (y.pc,saved y.s y.b,y.s.r 0,y.b.log)
def target (s : State) (b : Bank) (i : Nat) :=
  let rem := if i == 0 then s.r 1 else s.r 1 - ScanLaw.idx (16*i)
  let out := s.r 2-rem+((FoldMask.word (b.q i)).reverse.clz >>> 2)
  ((s.r 30).toNat,saved s b,out,b.log)

def Valid (p : Text) (entry : Nat) := ∀ m s b n,
  (Reach.run p m entry (n+20) s b).map observe = some
    (select b (target s b 0) (target s b 1) (target s b 2) (target s b 3))
end Switch
