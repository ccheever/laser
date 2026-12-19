-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedResult
import FeedMachine
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 1200000
set_option maxRecDepth 8192

variable {a : Views} {e : Env} {s : State} {n : Nat}

theorem closed (bound : Areas a) : (process a).Closed writer.words := by
  rintro ⟨i,n,u⟩ e s h
  obtain ⟨regs,le,mem,locals⟩ := h
  refine ⟨by simp [process],_,iteration bound regs le mem locals,?_⟩
  exact fun _ _ _ step _ => advance bound (i:=i) (n:=n) (s:=s) (u:=u) (e:=e)
    ⟨regs,le,mem,locals⟩ step

-- For an accepted call the exact log also supplies the next readable
-- prefix, including on an early stop and after any number of pops.
theorem valid (ep : Epilogue) (ok : args a e s) (used : W (s.r 4) = n) (slot : Slot e)
    (loan : Loans a e) (mem : accessible a e.read n) :
    ∃ b w i j, b ≤ budget a 0 + 3 ∧ i ≤ a.len ∧
      agrees ep e s b w (pack i j) ∧ Wide.inside a.ptr a.cap w = true ∧
      accessible a (Edit.replay e w).read j := by
  have small := mem.2.1
  have good := mem.2.2.1
  have allowed : ¬(a.cap > 1048576 ∨ n > a.cap) := by omega
  obtain ⟨exit,t,w,_,r,h⟩ := start ok used
  cases exit with
  | ret => contradiction
  | cut k =>
    simp only [initialPost,ite_eq_right allowed] at h
    obtain ⟨rfl,rfl,state⟩ := h
    obtain ⟨u,walked,locals⟩ := enter (m:=e.read) s.r ok.2.2.1 ok.2.2.2.1
      ok.2.2.2.2.1 ok.2.2.2.2.2 used small good
    obtain ⟨last,v,w,_,r',finish⟩ := (process a).run (closed loan.toAreas)
      (x:=⟨0,n,u⟩) (e:=e) (s:=t) ⟨state,Nat.zero_le _,mem,locals⟩
    obtain ⟨rfl,clear,out,inside,i,j,le,value,readable,rest⟩ := finish
    obtain ⟨b,cost,source⟩ := Source.follow (e:=e) walked rest (Nat.le_refl _)
    refine ⟨b,w,i,j,cost,le,?_,inside,readable⟩
    refine Wide.connect _ _ _ _ rfl ok.1 ok.2.1 (safe loan slot inside)
      roles.2.2.2.1 source ⟨publishPC,v,r.thenRun r',?_⟩
    have fit := loan.len
    have count := readable.2.2.1
    exact ep.publish slot.fits clear out value (by unfold pack; omega) (.inl rfl)

#print axioms valid
end Trail.Feed
