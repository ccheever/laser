-- @ref LLP 0049.017.014#chunk-contracts
import Pause

namespace Cycle
open Pause Route

variable {σ α ι : Type}

-- A local obligation for an uninterrupted execution. Removing the
-- iteration leaves its actual continuation at *every* remaining budget,
-- including zero. This proves observation equality. If both executions
-- always fail the equation is trivial. Solves requires success.
def Edge (c : Code) (p : Policy σ α) (x y : Point σ) (cost : Nat) :=
  0 < cost ∧ ∀ n, x.run c p (n+cost) = y.run c p n

-- The real budget includes the last observation. One less must fail.
def Solves (c : Code) (p : Policy σ α) (x : Point σ) (fuel : Nat)
    (post : α → Prop) :=
  0 < fuel ∧ x.run c p (fuel-1) = none ∧
    Meets c p x fuel (fun result => ∃ y, result = some y ∧ post y)

variable {c : Code} {p : Policy σ α} {x y : Point σ} {cost rest : Nat}
    {here there : α → Prop}

def Hit (c : Code) (p : Policy σ α) (x : Point σ) (cuts : List Nat)
    (cost : Nat) (y : Point σ) :=
  x.run c (before p cuts) (cost+1) = some y ∧ x.run c (before p cuts) cost = none

theorem measured {cuts : List Nat} (pos : 0 < cost) (hit : Hit c p x cuts cost y) :
    Edge c p x y cost := by
  obtain ⟨k,lt,eq,stable⟩ := sound c p cuts (cost+1) x.pc x.s x.data y hit.1
  have used : k = cost := by
    apply Classical.byContradiction
    intro bad
    have e := stable (cost-1-k)
    dsimp only at e
    rw [show cost-1-k+1+k=cost by omega] at e
    cases hit.2.symm.trans e
  rw [←used]
  exact ⟨by omega,eq⟩

theorem Edge.thenDo {z : Point σ} (a : Edge c p x y cost) (b : Edge c p y z rest) :
    Edge c p x z (cost+rest) := by
  refine ⟨Nat.add_pos_left a.1 _,?_⟩
  intro n
  rw [show n+(cost+rest)=n+rest+cost by omega,a.2,b.2]

theorem prepend (go : Edge c p x y cost)
    (tail : Solves c p y rest there) (use : ∀ z, there z → here z) :
    Solves c p x (cost+rest) here := by
  obtain ⟨_,step⟩ := go
  obtain ⟨room,short,after⟩ := tail
  refine ⟨by omega,?_,?_⟩
  · rw [show cost+rest-1=rest-1+cost by omega,step,short]
  intro extra
  rw [show extra+(cost+rest)=extra+rest+cost by omega,step]
  obtain ⟨z,eq,holds⟩ := after extra
  exact ⟨z,eq,use z holds⟩

-- A proof author chooses cut points, ghost state, a budget and a
-- postcondition per point. Different edges may have different costs.
-- Already needed for composition, the remaining budget is also the rank.
structure Plan (σ α ι : Type) where
  budget : ι → Nat
  inv : ι → Point σ → Prop
  post : ι → Point σ → α → Prop

def Checked (c : Code) (p : Policy σ α) (q : Plan σ α ι) :=
  ∀ i x, q.inv i x →
    Solves c p x (q.budget i) (q.post i x) ∨
    ∃ j y cost, q.budget i = cost + q.budget j ∧
      Edge c p x y cost ∧ q.inv j y ∧ ∀ z, q.post j y z → q.post i x z

theorem run {q : Plan σ α ι} (check : Checked c p q)
    (i : ι) (x : Point σ) (ok : q.inv i x) :
    Solves c p x (q.budget i) (q.post i x) := by
  rcases check i x ok with done | ⟨j,y,cost,count,go,next,use⟩
  · exact done
  have less : q.budget j < q.budget i := by rw [count]; exact Nat.lt_add_of_pos_left go.1
  rw [count]
  exact prepend go (run check j y next) use
termination_by q.budget i

end Cycle
