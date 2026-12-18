-- @ref LLP 0049.019.007#carry-words-in-preserved-registers
import Legs
namespace ArmBlock

-- Give every clobber an arbitrary return value. Fill all preserved
-- locations from the actual call entry, including the installed LR.
def Frame.bank (f : Frame) (s u : State) : State :=
  {u with
    r := fun j => if f.scalar j then u.r j else s.r j
    v := fun j => if f.vector j then u.v j else s.v j
    f := if f.flags then u.f else s.f}

theorem Frame.bank_kept (f : Frame) (s u : State) : f.kept s (f.bank s u) :=
  ⟨fun _ h => by simp [bank,h],fun _ h => by simp [bank,h],fun h => by simp [bank,h]⟩

theorem Frame.kept.bank_eq {f : Frame} {s u : State} (h : f.kept s u) :
    f.bank s u = u := by
  have r : (fun j => if f.scalar j then u.r j else s.r j) = u.r := by
    funext j
    cases b : f.scalar j
    · exact (h.1 j b).symm
    · rfl
  have v : (fun j => if f.vector j then u.v j else s.v j) = u.v := by
    funext j
    cases b : f.vector j
    · exact (h.2.1 j b).symm
    · rfl
  have flags : (if f.flags then u.f else s.f) = u.f := by
    cases b : f.flags
    · exact (h.2.2 b).symm
    · rfl
  simp only [Frame.bank,r,v,flags]

theorem wordX (x : Nat) : W (X x) = W x :=
  Nat.mod_mod_of_dvd x (by decide : 4294967296 ∣ 18446744073709551616)

#print axioms Frame.kept.bank_eq
end ArmBlock
