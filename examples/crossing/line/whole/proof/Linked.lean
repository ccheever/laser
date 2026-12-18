-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import Bridge
import Hit
open ArmBlock Line.Search Laser.Dispatch
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
theorem checkedImage : Layout words := by constructor <;> decide +kernel

theorem linkedHit {i : Input} {s : State} (a : Args i s) (ready : i.ok → Ready i) :
    ∃ t, Runs words i.env 0 s 96 t ∧ fetch words 96 = some .ret ∧
      t.r 0 = 0 ∧ t.result = some i.spec :=
  correct checkedImage a ready
#print axioms linkedHit

-- Explicitly erase the ability to read anything beyond valid, initialized
-- words, or anything at all if the API guard fails.
def restrict (i : Input) : Env :=
  {i.env with read := fun p =>
    if i.ok ∧ i.base ≤ p ∧ p < i.base+4*i.n ∧ p%4=0 then i.env.read p else none}

theorem reads {i : Input} {p x : Nat} (r : (restrict i).read p = some x) :
    i.ok ∧ ∃ j, j < i.n ∧ p = i.ptr j ∧ i.env.read p = some x := by
  simp only [restrict] at r
  split at r
  · rename_i b
    have := i.aligned.2.1
    refine ⟨b.1, (p-i.base)/4, ?_, ?_, r⟩
    · omega
    · unfold Input.ptr; omega
  · contradiction

theorem boundedHit {i : Input} {s : State} (a : Args i s) (ready : i.ok → Ready i) :
    ∃ t, Runs words (restrict i) 0 s 96 t ∧ fetch words 96 = some .ret ∧
      t.r 0 = 0 ∧ t.result = some i.spec ∧ clobbers.kept s t := by
  let j : Input := {i with env := restrict i}
  have args : Args j s := ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩
  have narrowRead : j.ok → Ready j := by
    intro ok
    have v := ready ok
    refine ⟨ok,v.sorted,v.fits,?_⟩
    intro k b
    change (restrict i).read (i.base+4*k) = some (i.e (k+1))
    change k < i.n at b
    have := i.aligned.2.1
    simp only [restrict]
    rw [ite_eq_left (And.intro v.ok (by omega)), v.init k b]
  obtain ⟨t,r,ret,status,result⟩ := linkedHit args narrowRead
  exact ⟨t,r,ret,status,result,Frame.preserved frameCheck r⟩

#print axioms reads
#print axioms boundedHit
