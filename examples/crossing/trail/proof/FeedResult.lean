-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedRelation
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 1500000
set_option maxRecDepth 8192

section Contract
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

end Contract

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

-- @ref LLP 0049.019.007#trail-caller — derive only what the caller
-- requires at RET. The output store alone cannot license a register.
structure Epilogue where
  test : Nat → State → Bool
  publish : ∀ {e : Env} {s : State} {pc x : Nat}, e.output+8 ≤ 18446744073709551616 →
    s.result = none → s.r 5 = e.output → s.r 6 = x → x < 18446744073709551616 →
    (pc = publishPC ∨ pc = badPC) →
    Wide.End writer.words e pc s x (fun u => test x u = true)

-- Symbolically replay the linked exit through its actual RET.
-- Residual return obligations are left to the client.
macro "check_exit" need:term : tactic => `(tactic| (
    intro e s pc x fits clear slot value size whereAt
    suffices h : Wide.finishWith ($need x) writer.words x [] e pc s [] = true from
      (Wide.endOfWith h).2
    have base : X e.output = e.output := Nat.mod_eq_of_lt (by omega)
    have good : X x = x := Nat.mod_eq_of_lt size
    have f : fetch writer.words pc = some (.output64 6 5 (.plus 0)) := by
      cases whereAt <;> subst pc <;> decide +kernel
    simp [Wide.finishWith,f,clear,above,slot,base,value,good]
    cases whereAt <;> subst pc
    all_goals
      conv in writer.words.length => cbv
      repeat
        rw [Trace.seek]
        conv in fetch _ _ => cbv
        simp [Wide.exit]
        try
          rw [Trace.step_iff]
          simp [Path.step,Path.change,Path.ordinary,ArmBlock.next,exec]
      simp [Wide.returned,State.set, *] <;> first | decide +kernel | skip))

def ordinaryExit : Epilogue := ⟨fun _ _ => true, by check_exit (fun _ _ => true)⟩

def agrees (ep : Epilogue) (e : Env) (s : State) (b : Nat) (w : Writes) (x : Nat) :=
  Wide.Matches writer.source writer.words writer.frame (fun u => ep.test x u = true) e s b w x

theorem reject (ep : Epilogue) (ok : args a e s) (used : W (s.r 4) = n) (slot : Slot e)
    (bad : a.cap > 1048576 ∨ n > a.cap) :
    agrees ep e s 2 [] 18446744073709551615 := by
  refine Wide.connect _ _ _ _ rfl ok.1 ok.2.1
    ⟨slot.align,slot.fits,by simp⟩ roles.2.2.2.1 (invalid s.r ok.2.2.2.2.2 used bad) ?_
  obtain ⟨exit,t,w,_,r,h⟩ := start ok used
  cases exit with
  | ret => contradiction
  | cut k =>
    simp only [initialPost,ite_eq_left bad] at h
    obtain ⟨rfl,rfl,clear,out,value⟩ := h
    exact ⟨badPC,t,r,ep.publish slot.fits clear out value (by decide) (.inr rfl)⟩

#print axioms reject
end Trail.Feed
