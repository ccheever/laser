-- @ref LLP 0049.019.007#trail-caller
import Trail
import Carry
import Request
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

-- The memory route imposes no postcondition on a scratch register.
-- Forwarding requests only the low word and checks both exits.
def needsCount (x : Nat) (u : State) : Bool :=
  !fromRegister || W (u.r 6) == W x

def delivery : Epilogue := ⟨needsCount, by
  check_exit needsCount
  all_goals simp [needsCount,fromRegister, *] <;> decide +kernel⟩

#print axioms delivery

-- A claim on the actual caller. The writer is allowed to choose
-- every value in every register it declares clobbered. Only the
-- chosen input can provide the live count to the consuming call.
def valueFrom (viaReg : Bool) (u : State) (y : Nat) :=
  if viaReg then W (u.r 6) else W y

def Supplies (viaReg : Bool) (xs : List CallOp) :=
  ∀ (s : State) (base pc : Nat) (m : Memory), base%16 = 0 →
    s.r 2 < 18446744073709551616 → s.r 5%8 = 0 → s.r 5+16 ≤ 18446744073709551616 →
    ∃ a, Link.enter base pc xs ⟨s,m,base+16,none⟩ = some a ∧
      a.sp%16 = 0 ∧ a.mem = m ∧ a.regs.r 30 = returnPc pc xs ∧
      (∀ v e, args v e s → args v e a.regs) ∧ a.regs.r 4 = s.r 4 ∧
      ∀ (u : State) (mem : Memory) (y : Nat), mem (s.r 5) = some (W y) →
        ∃ b, Link.resume base xs (a.back (writer.frame.bank a.regs u) mem) = some b ∧
          b.regs.r 0 = s.r 2 ∧ W (b.regs.r 1) = W (s.r 3) ∧ W (b.regs.r 2) = valueFrom viaReg u y ∧
          b.regs.r 3 = s.r 5 + 8 ∧ b.regs.result = none ∧
          b.regs.r 29 = s.r 29 ∧ b.regs.r 30 = s.r 30 ∧
          b.sp = base+16 ∧ b.saved = none ∧ b.mem = mem

theorem supplied : Supplies fromRegister caller.ops := by
  intro s base pc m aligned line slot bound
  have address : X (s.r 5) = s.r 5 := Nat.mod_eq_of_lt (by omega)
  have next : X (s.r 5+8) = s.r 5+8 := Nat.mod_eq_of_lt (by omega)
  have cellAligned : s.r 5%4 = 0 := by omega
  have basePtr : X (s.r 2) = s.r 2 := Nat.mod_eq_of_lt line
  have role : writer = mainEntry := by rfl
  simp [Link.enter,lead,List.takeWhile,caller,localOp,Link.segment,localStep,guard,aligned,
    Cpu.set,State.set]
  refine ⟨fun _ _ h => ⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,h.2.2.2.2.2⟩,?_⟩
  intro u mem y cell
  simp [Link.resume,lead,List.takeWhile,List.dropWhile,Link.after,localOp,Link.segment,localStep,
    Cpu.back,Cpu.set,State.set,guard,LinkedEntry.frame,mainEntry,Frame.bank,
    *]
  simp [valueFrom,fromRegister,W,X]

#print axioms supplied
end Trail.Feed.Charge
