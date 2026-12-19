-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Trail
import Carry
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable

-- A choice of location contributes no assumption. Read from the
-- returned register bank and the independently published low cell.
structure Carrier where
  project : (Nat → Nat) → Nat → Nat

def cell : Carrier := ⟨fun _ y => y⟩
def register (i : Nat) : Carrier := ⟨fun r _ => r i⟩
def Carrier.read (c : Carrier) (u : State) (y : Nat) := W (c.project u.r (W y))
def Carrier.test (c : Carrier) (x : Nat) (u : State) := decide (c.read u x = W x)

-- Establish slot preservation unconditionally. A load through the
-- returned base can then use the publication at the entry base.
def Supplies (c : Carrier) (xs : List CallOp) :=
  ∀ (s : State) (base pc : Nat) (m : Memory), base%16 = 0 →
    s.r 2 < 18446744073709551616 → s.r 5%8 = 0 → s.r 5+16 ≤ 18446744073709551616 →
    ∃ a, Link.enter base pc xs ⟨s,m,base+16,none⟩ = some a ∧
      a.sp%16 = 0 ∧ a.mem = m ∧ a.regs.r 30 = returnPc pc xs ∧
      (∀ v e, args v e s → args v e a.regs) ∧ a.regs.r 4 = s.r 4 ∧
      ∀ u : State, let r := writer.frame.bank a.regs u
        r.r 5 = s.r 5 ∧ ∀ (mem : Memory) (y : Nat), mem (r.r 5) = some (W y) →
          ∃ b, Link.resume base xs (a.back r mem) = some b ∧
            b.regs.r 0 = s.r 2 ∧ W (b.regs.r 1) = W (s.r 3) ∧ W (b.regs.r 2) = c.read r y ∧
            b.regs.r 3 = s.r 5 + 8 ∧ b.regs.result = none ∧
            b.regs.r 29 = s.r 29 ∧ b.regs.r 30 = s.r 30 ∧
            b.sp = base+16 ∧ b.saved = none ∧ b.mem = mem

-- Both certificates refer to the same projection. A trivial exit
-- test cannot be paired with a more demanding transport.
structure Handoff where
  carrier : Carrier
  exits : Epilogue
  checked : exits.test = carrier.test
  arrival : Supplies carrier caller.ops

theorem Handoff.arrived (h : Handoff) {u : State} {x j : Nat}
    (packet : h.exits.test x u = true) (low : W x = j) :
    h.carrier.read u j = j := by
  rw [h.checked,Carrier.test] at packet
  have same := of_decide_eq_true packet
  rw [← low]
  simpa only [Carrier.read,Path.word32] using same

end Trail.Feed.Charge
