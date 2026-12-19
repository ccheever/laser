-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedRelation
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 1500000
set_option maxRecDepth 8192

-- All bytes of both linked bodies must remain disjoint from
-- writable memory, including the ABI publication.
def offCode (p size : Nat) :=
  (p+size ≤ writer.origin ∨ writer.origin+writer.bytes ≤ p) ∧
  (p+size ≤ reader.origin ∨ reader.origin+reader.bytes ≤ p)

structure Slot (e : Env) : Prop where
  origin : e.origin = writer.origin
  align : e.output%8 = 0
  fits : e.output+8 ≤ 18446744073709551616
  text : offCode e.output 8

structure Loans (a : Views) (e : Env) : Prop extends Areas a where
  input : 0 < a.len → (a.src+4*a.len ≤ e.output ∨ e.output+8 ≤ a.src)
  data : 0 < a.cap → (a.ptr+4*a.cap ≤ e.output ∨ e.output+8 ≤ a.ptr)
  text : 0 < a.cap → offCode a.ptr (4*a.cap)

variable {a : Views} {e : Env} {s : State} {x pc n : Nat} {w : Writes}

theorem safe (loan : Loans a e) (slot : Slot e)
    (inside : Wide.inside a.ptr a.cap w = true) : Edit.SlotFor 8 e w := by
  by_cases pos : 0 < a.cap
  · exact Wide.slot e inside slot.align slot.fits (loan.data pos)
  refine ⟨slot.align,slot.fits,?_⟩
  intro p v mem
  have h := of_decide_eq_true (List.all_eq_true.mp inside (p,v) mem)
  change a.ptr ≤ p ∧ p%4 = 0 ∧ p+4 ≤ a.ptr+4*a.cap at h
  omega

theorem publish (fits : e.output+8 ≤ 18446744073709551616)
    (clear : s.result = none) (slot : s.r 5 = e.output) (value : s.r 6 = x)
    (size : x < 18446744073709551616) (whereAt : pc = publishPC ∨ pc = badPC) :
    Wide.End writer.words e pc s x := by
  have image : fetch writer.words pc = some (.output64 6 5 (.plus 0)) ∧
      fetch writer.words (pc+1) = some (.act (.mov 0 0)) ∧
      fetch writer.words (pc+2) = some .ret := by
    rcases whereAt with rfl|rfl <;> decide +kernel
  refine ⟨clear,6,5,.plus 0,pc+2,({s with result := some x} : State).set 0 0,
    image.1,?_,?_,.plain image.2.1 rfl .same,image.2.2,rfl,rfl,trivial⟩
  · rw [above,slot,Nat.add_zero]; exact Nat.mod_eq_of_lt (by omega)
  · rw [value]; exact Nat.mod_eq_of_lt size

def agrees (e : Env) (s : State) (b : Nat) (w : Writes) (x : Nat) :=
  Wide.Matches writer.source writer.words writer.frame (fun _ => True) e s b w x

theorem reject (ok : args a e s) (used : W (s.r 4) = n) (slot : Slot e)
    (bad : a.cap > 1048576 ∨ n > a.cap) :
    agrees e s 2 [] 18446744073709551615 := by
  refine Wide.connect _ _ _ _ rfl ok.1 ok.2.1
    ⟨slot.align,slot.fits,by simp⟩ roles.2.2.2.1 (invalid s.r ok.2.2.2.2.2 used bad) ?_
  obtain ⟨exit,t,w,_,r,h⟩ := start ok used
  cases exit with
  | ret => contradiction
  | cut k =>
    simp only [initialPost,ite_eq_left bad] at h
    obtain ⟨rfl,rfl,clear,out,value⟩ := h
    exact ⟨badPC,t,r,publish slot.fits clear out value (by decide) (.inr rfl)⟩

#print axioms reject
end Trail.Feed
