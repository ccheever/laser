-- @ref LLP 0049.019.007#trail-caller
import Trail
namespace Trail.Feed.Charge
open ArmBlock Laser.Portable

-- A receipt is usable even if the caller shortens the live prefix
-- and replaces the input. Only the retained words need to survive.
def Reusable (a : Views) (m : Memory) (out n : Nat) :=
  m out = some n ∧ Ready a.cap n m a.ptr ∧
  ∀ (b : Views) (fresh : Memory) (k : Nat),
    b.ptr = a.ptr → b.cap = a.cap → k ≤ n →
    (∀ j, j < k → fresh (a.ptr+4*j) = m (a.ptr+4*j)) →
    Ready b.len b.len fresh b.src → accessible b fresh k

theorem reuse {a : Views} {e : Env} {w : Writes} {i n q total : Nat}
    (saved : stored a e w i n q total) (live : Ready a.cap n (Edit.replay e w).read a.ptr) :
    Reusable a (receipt e w i n q total) e.output n := by
  have now : Ready a.cap n (receipt e w i n q total) a.ptr := by
    refine ⟨live.1,live.2.1,?_⟩
    intro j hj
    have keep := saved.2.2.2.1 j (Nat.lt_of_lt_of_le hj live.2.1)
    obtain ⟨x,read⟩ := live.2.2 j hj
    change applyWrites e.read w (a.ptr+4*j) = some x at read
    rw [lastAppend] at read
    refine ⟨x,keep.trans ?_⟩
    cases h : lastAt (a.ptr+4*j) w <;> rw [h] at read <;> exact read
  refine ⟨saved.2.1,now,?_⟩
  intro b fresh k ptr cap le unchanged src
  refine ⟨src,?_⟩
  rw [ptr,cap]
  have old := shorter now k le
  refine ⟨old.1,old.2.1,?_⟩
  intro j hj
  rw [unchanged j hj]
  exact old.2.2 j hj

#print axioms reuse
end Trail.Feed.Charge
