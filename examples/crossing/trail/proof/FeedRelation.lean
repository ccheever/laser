-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedEntry
import Relate
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable

variable {a : Views} {e : Env} {m : Memory} {n : Nat} {w : Writes}

theorem updated (bound : Areas a) (ok : accessible a m n)
    (log : w = [] ∨ (n < a.cap ∧ ∃ x, w = [(a.ptr+4*n,x)])) :
    Wide.inside a.ptr a.cap w = true ∧ accessible a (applyWrites m w) (after n w) := by
  obtain ⟨source,buf⟩ := ok
  rcases log with rfl | ⟨room,x,rfl⟩
  · exact ⟨rfl,source,shorter buf _ (by simp [after])⟩
  obtain ⟨align,_⟩ := bound.buf (by omega)
  have inside : Wide.inside a.ptr a.cap [(a.ptr+4*n,x)] = true := by
    simp [Wide.inside]; omega
  refine ⟨inside,⟨source.1,source.2.1,?_⟩,buf.1,room,?_⟩
  · intro j hj
    have apart := bound.apart
    rw [confinement inside _ 0 (by omega)]
    exact source.2.2 j hj
  · intro j hj
    change j < n+1 at hj
    by_cases same : j = n
    · exact ⟨x,by simp [applyWrites,update,same]⟩
    have ne : a.ptr+4*j ≠ a.ptr+4*n := by omega
    simp only [applyWrites,update,ite_eq_right ne]
    exact buf.2.2 j (by omega)

structure Mark where
  i : Nat
  n : Nat
  locals : Locals

section Contract
def budget (a : Views) (i : Nat) := 12*(a.len-i+1)

end Contract

-- @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
def completed (a : Views) (e : Env) (mark : Mark) (t : State) (w : Writes) :=
  t.result = none ∧ t.r 5 = e.output ∧
  Wide.inside a.ptr a.cap w = true ∧
  ∃ i n, i ≤ a.len ∧ t.r 6 = pack i n ∧ accessible a (applyWrites e.read w) n ∧
    Source e mark.locals cursor (budget a mark.i) w (pack i n)

def final (a : Views) (e : Env) (mark : Mark) : Post := fun exit t w =>
  exit = .cut publishPC ∧ completed a e mark t w

def process (a : Views) : Loop Mark where
  headers := [header]
  exits := [publishPC]
  pc := fun _ => header
  rank := fun mark => a.len-mark.i
  live := fun mark e s => regs a e s mark.i mark.n ∧ mark.i ≤ a.len ∧
    accessible a e.read mark.n ∧ ready a mark.locals mark.i mark.n
  goal := fun mark e => final a e mark

-- Transport only the invariant. The source loop's header, exits and
-- control obligations remain private to the original schedule.
abbrev incoming (a : Views) := (process a).live

-- @ref LLP 0049.017.011#replacing-the-writer
-- A portable prefix can span several source iterations. Its continuation
-- must work for every suffix, using the exact memory left by that prefix.
def Prefix (a : Views) (e : Env) (u : Locals) (i n j m : Nat) (w : Writes) :=
  ∃ v, ready a v j m ∧ accessible a (Edit.replay e w).read m ∧
    ∀ last z edits, final a (Edit.replay e w) ⟨j,m,v⟩ last z edits →
      final a e ⟨i,n,u⟩ last z (w++edits)

theorem one (bound : Areas a) {i u} (mem : accessible a e.read n) (more : i < a.len)
    (walk : proceeds a e.read u w (i+1) (after n w))
    (log : w = [] ∨ (n < a.cap ∧ ∃ x, w = [(a.ptr+4*n,x)])) :
    Prefix a e u i n (i+1) (after n w) w := by
  obtain ⟨cost,v,cheap,walked,next⟩ := walk
  obtain ⟨within,available⟩ := updated bound mem log
  refine ⟨v,next,available,?_⟩
  intro last z edits suffix
  obtain ⟨atExit,clear,out,inside,j,b,le',value,readable,tail⟩ := suffix
  refine ⟨atExit,clear,out,?_,j,b,le',value,?_,?_⟩
  · simpa only [Wide.inside,List.all_append,Bool.and_eq_true] using
      And.intro within inside
  · change accessible a (Edit.replay e (w++edits)).read b
    rw [Edit.replay_append]
    exact readable
  · exact Source.back walked tail (by simp only [budget]; omega)

theorem advance (bound : Areas a) {i u s}
    (ok : (process a).live ⟨i,n,u⟩ e s) {exit t}
    (step : visit a e u i n exit t w) :
    (process a).nextGoal ⟨i,n,u⟩ e exit t w := by
  obtain ⟨_,le,mem,_⟩ := ok
  have distinct : publishPC ≠ header := by decide +kernel
  cases exit with
  | ret => contradiction
  | cut k =>
    simp only [visit] at step
    split at step
    · rename_i atHeader
      subst k
      obtain ⟨more,walk,regs',log⟩ := step
      obtain ⟨v,next,available,accept⟩ := one bound mem more walk log
      simp only [Loop.nextGoal,process,List.mem_singleton,ite_true]
      exact ⟨⟨i+1,after n w,v⟩,trivial,by dsimp; omega,⟨regs',more,available,next⟩,accept⟩
    · obtain ⟨rfl,rfl,clear,out,value,b,cheap,done⟩ := step
      simp only [Loop.nextGoal,process,List.mem_singleton,ite_eq_right distinct]
      exact ⟨rfl,clear,out,rfl,i,n,le,value,mem,b,by unfold budget; dsimp; omega,done⟩

#print axioms advance
end Trail.Feed
