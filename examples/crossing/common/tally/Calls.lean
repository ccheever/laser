-- @ref LLP 0049.017.014#frozen-counter-trial
import Route

namespace Calls
open Route

-- A private call returns normally with arbitrary new contents in its
-- clobber set. Other registers survive. BL itself updates LR.
structure Binding where
  atPC : Nat
  result : Nat
  value : Word
  clobbers : Nat → Bool
  fresh : Regs

structure Event where
  target : Nat
  first : Word
  count : Word
  second : Word
  size : Word
  deriving DecidableEq, Repr

structure Receipt where
  value : Word
  destination : Word
  calls : List Event
  deriving DecidableEq, Repr

def apply (b : Binding) (link : Word) (s : State) : State where
  r i := if i == b.result then b.value
         else if b.clobbers i then b.fresh i
         else if i == 30 then link
         else s.r i

def privateCalls (bindings : List Binding) : Policy (List Event) Receipt where
  fetch := extended
  call dest link s log := do
    let b ← bindings.find? (fun v => dest == (v.atPC : Int))
    let event := Event.mk b.atPC (s.r 0) (low (s.r 1)) (s.r 2) (low (s.r 3))
    return (apply b link s, event :: log)
  done s log dest := some ⟨s.r 0,dest,log.reverse⟩

-- The two physical calls have distinct return values and independent
-- clobbers. Both can freely choose all the scratch registers x8..x11.
def convention (v u : Nat) (a b : Word) (x y : Regs) :=
  let scratch := fun i => 8 ≤ i && i ≤ 11
  privateCalls [⟨v,10,a,scratch,x⟩,⟨u,10,b,scratch,y⟩]

def law (v u : Nat) (r : Regs) (a : Word) : Option Receipt :=
  let k := low (r 2)
  let bins := low (r 1 - r 2)
  let first := Event.mk v (r 0) k bins bins
  let second := Event.mk u (r 0) k (r 0 + k*4) bins
  if low (r 1) < k then some ⟨1,r 30,[]⟩ else
  if low a = k then some ⟨0,r 30,[first,second]⟩
  else some ⟨low a + 2,r 30,[first]⟩

theorem low_low (x : Word) : low (low x) = low x := by
  simp [low]

-- Observe the callee state on entry to a selected BL. The continuation
-- is only a cut point. An ordinary jump there supplies no evidence.
def atCall (dest returnPC : Nat) : Policy (Option Regs) Regs where
  fetch := extended
  exits := [returnPC]
  call target link s _ := do
    guard (target == (dest : Int) && link == BitVec.ofNat 64 returnPC)
    return (s,some (s.set 30 link).r)
  obs _ log _ := log

end Calls
