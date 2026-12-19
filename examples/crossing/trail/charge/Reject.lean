-- @ref LLP 0049.019.007#trail-caller
import BridgeCalls
import Forward
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

-- The reader must reject the all-ones length as well. No readable
-- input, initialized prefix or writable trail is assumed here.
theorem rejected {a : Views} {e : Env} {s : State} {base n : Nat} {area : Area}
    (entry : args a e s) (count : W (s.r 4) = n)
    (frame : ReturnLink s) (aligned : base%16 = 0)
    (ptr : a.ptr < 18446744073709551616)
    (out : e.output+16 ≤ 18446744073709551616)
    (slot : Slot e) (text : offCode (e.output+8) 4)
    (bad : a.cap > 1048576 ∨ n > a.cap)
    (room : Separated caller linkedEntries base (base+16) area)
    (data : ∀ p x, e.read p = some x → area p)
    (outArea : area e.output ∧ area (e.output+4) ∧ area (e.output+8)) :
    ∃ t, Recorded caller linkedEntries base area ⟨s,e.read,base+16,none⟩ t [[],[]] ∧
      t.mem e.output = some 4294967295 ∧ t.mem (e.output+4) = some 4294967295 ∧
      t.mem (e.output+8) = some 4294967295 ∧
      ∀ p, p ≠ e.output → p ≠ e.output+4 → p ≠ e.output+8 → t.mem p = e.read p := by
  let failure := fun i j (_ : Nat) (w : Writes) price =>
    i = 4294967295 ∧ j = 4294967295 ∧ w = [] ∧ price = 4294967295
  have step := bridge handoff entry count frame aligned ptr out slot room data outArea failure
  suffices h : ∀ r, args a e r → W (r.r 4) = n →
      ∃ i j b w price, i < 4294967296 ∧ j < 4294967296 ∧
        agrees delivery e r b w (pack i j) ∧ (∀ p x, (p,x) ∈ w → area p) ∧
        failure i j b w price ∧ Reads a e w i j price by
    obtain ⟨i,j,b,w,price,a1,a2,t,⟨rfl,rfl,rfl,rfl⟩,_,_,_,_,_,_,_,exec,last,_⟩ := step h
    refine ⟨t,exec,?_⟩
    rw [last]
    have cells := published (Edit.replay e []) 4294967295 4294967295 (by decide) (by decide)
    refine ⟨?_,?_,?_,?_⟩
    · simp [receipt,update]
      exact cells.1
    · simp [receipt,update]
      exact cells.2
    · simp [receipt,update]
    · intro p lo hi later
      simp [receipt,update,later,publishedEnv,Wide.publish,Edit.replay,Edit.pairW,applyWrites,lo,hi]
  intro r ok used
  obtain ⟨agreed,lo,_,_⟩ := feedInvalid delivery ok used slot bad
  refine ⟨4294967295,4294967295,2,[],4294967295,by decide,by decide,
    agreed,by simp,⟨rfl,rfl,rfl,rfl⟩,?_⟩
  let m := publishedEnv e [] 4294967295 4294967295 (e.output+8)
  intro t setup
  have cell : m.read e.output = some 4294967295 := lo
  have live := Option.some.inj (setup.2.2.2.1.symm.trans cell)
  have fit : e.output+8+4 ≤ 18446744073709551616 := by omega
  have align := slot.align
  have clean : Fare.clean m t := ⟨setup.1,setup.2.2.2.2,fit⟩
  exact (fareInvalid clean rfl
    ⟨show (e.output+8)%4 = 0 by omega,fit,by simp⟩ text setup.2.1 setup.2.2.1 live
    (by omega)).2.2

#print axioms rejected
end Trail.Feed.Charge
