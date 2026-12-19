-- @ref LLP 0049.019.006#cross-the-slot
import Wide
namespace Laser.Portable

section BoundImage
def linked? (name : String) :=
  unique? (linkedEntries.filter fun a => a.source.name == spelling name)

abbrev linked (name : String) (ok : (linked? name).isSome := by decide +kernel) :=
  (linked? name).get ok

end BoundImage

def LinkedEntry.location? (a : LinkedEntry) (name : String) := do
  position? a.words a.labels (← a.names) name

def LinkedEntry.frame (a : LinkedEntry) : ArmBlock.Frame :=
  ⟨a.gpr.contains,a.simd.contains,a.nzcv⟩
end Laser.Portable

namespace ArmBlock.Wide
open Laser.Portable

-- The two implicit ABI stores are separate from the portable writes.
-- Read the published count without a default for missing memory.
theorem cells (e : Env) (x : Nat) :
    (publish e x).read e.output = some (word x) ∧
    (publish e x).read (e.output+4) = some (word (x / 4294967296)) := by
  simp [publish,Edit.pairW,Edit.replay,applyWrites,update,word,W]

def high (e : Env) (x : Nat) :=
  ((publish e x).read (e.output+4)).get (by rw [(cells e x).2]; rfl)

theorem decoded (e : Env) (x : Nat) : high e x = word (x / 4294967296) := by
  unfold high
  simp [(cells e x).2]

theorem untouched (e : Env) (x p : Nat) (free : p < e.output ∨ e.output+8 ≤ p) :
    (publish e x).read p = e.read p := by
  simp [publish,Edit.pairW,Edit.replay,applyWrites,update,show p ≠ e.output by omega,
    show p ≠ e.output+4 by omega]

theorem logAnswer (w : Writes) (x : Nat) :
    (prependWrites w (.value x)).answer = some x := by
  induction w with
  | nil => rfl
  | cons p _ ih => cases p; exact ih

-- Every recorded edit must lie wholly within the destination.
def inside (base len : Nat) (w : Writes) :=
  w.all fun pv => decide (base ≤ pv.1 ∧ pv.1%4 = 0 ∧ pv.1+4 ≤ base+4*len)

theorem outside {base len w} (area : inside base len w = true) (q : Nat)
    (free : q < base ∨ base+4*len ≤ q) (x) :
    (prependWrites w (.value x)).avoids q := by
  induction w with
  | nil => trivial
  | cons p w ih =>
    obtain ⟨p,v⟩ := p
    simp only [inside,List.all_cons,Bool.and_eq_true,decide_eq_true_eq] at area
    exact ⟨by omega,ih area.2⟩

theorem slot {base len w} (e : Env) (area : inside base len w = true)
    (aligned : e.output%8 = 0) (extent : e.output+8 ≤ 18446744073709551616)
    (apart : base+4*len ≤ e.output ∨ e.output+8 ≤ base) : Edit.SlotFor 8 e w := by
  refine ⟨aligned,extent,?_⟩
  intro p v mem
  have h := of_decide_eq_true (List.all_eq_true.mp area (p,v) mem)
  change base ≤ p ∧ p%4 = 0 ∧ p+4 ≤ base+4*len at h
  omega
end ArmBlock.Wide
