-- @ref LLP 0049.017.014#frozen-counter-trial
import Calls
open Route
namespace Lap

-- An observational memory. Explicit u32 events in reverse execution
-- order. Authorization and initialization are separate obligations.
abbrev Memory := Word → Word
inductive Event
  | read (address : Word)
  | write (address value : Word)
  deriving DecidableEq, Repr

structure Log where
  mem : Memory
  events : List Event := []

def put (m : Memory) (a v : Word) : Memory := fun j => if j = a then v else m j

inductive Outcome where
  | next (r : Regs) (log : Log)
  | done (r : Regs) (link : Word) (log : Log)

def tracing (header : Nat) (first : Bool) : Policy Log Outcome where
  fetch := extended
  call _ _ _ _ := none
  exits := [header]
  canStop log := first || !log.events.isEmpty
  obs s log _ := some (.next s.r log)
  done s log dest := some (.done s.r dest log)
  load a log := some (log.mem a, {log with events := .read a :: log.events})
  store a v log := some ⟨put log.mem a v,.write a v :: log.events⟩

def change (r : Regs) (d : Nat) (v : Word) : Regs :=
  fun i => if i == d then v else r i

theorem change_twice (r : Regs) (d : Nat) (a b : Word) :
    change (change r d a) d b = change r d b := by
  funext i
  simp only [change]
  split <;> simp_all

def update (r : Regs) (m : Memory) : Outcome :=
  let addr := r 0 + low (r 10) * 4
  let key := low (m addr)
  let bin := r 2 + key * 4
  let amount := low (low (m bin) + 1)
  let t := change (change (change r 8 key) 9 amount) 10 (low (r 10 + 1))
  .next t ⟨put m bin amount,[.write bin amount,.read bin,.read addr]⟩

def law (r : Regs) (m : Memory) : Outcome :=
  if low (r 10) < low (r 1) then update r m
  else .done (change r 10 (low (r 1))) (r 30) ⟨m,[]⟩

-- The two reaching loads must really produce the incremented value.
-- For a repeated address the new value is visible on the next iteration.
theorem read_back (m : Memory) (a v : Word) : put m a v a = v := by simp [put]
theorem frame (m : Memory) (a v b : Word) (h : b ≠ a) : put m a v b = m b := by
  simp [put,h]
theorem duplicate (m : Memory) (a : Word) :
    let step := fun h => put h a (low (low (h a) + 1))
    step (step m) a = low (low (m a) + 2) := by
  simp only [read_back, Calls.low_low]
  simp [low, BitVec.setWidth_add, BitVec.add_assoc]

end Lap
