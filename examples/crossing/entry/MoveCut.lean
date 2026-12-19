-- @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
import Fragment
import Move

namespace ArmBlock.Fragment

-- A temporary return is a proof boundary only. The caller must
-- justify stopping the old run here and check the actual new exit.
def endAt (ws : Words) (pc : Nat) := ws.set pc 0xd65f03c0

variable {l r : Words} {i j k q : Nat}

theorem marked (valid : k < l.length) : fetch (endAt l k) k = some .ret := by
  rw [fetch,endAt,List.getElem?_set_self valid]
  rfl

theorem elsewhere (ws : Words) (ne : k ≠ i) :
    fetch (endAt ws k) i = fetch ws i := by
  rw [fetch,endAt,List.getElem?_set_ne ne]; rfl

def uniqueReturn (ws : Words) (q : Nat) : Bool :=
  (List.range ws.length).all fun n => decide (fetch ws n = some .ret → n = q)

theorem onlyReturn (ok : uniqueReturn r q = true) (hit : fetch r i = some .ret) :
    i = q := by
  have inside : i < r.length := by
    apply Classical.byContradiction
    intro outside
    simp [fetch,List.getElem?_eq_none (Nat.le_of_not_lt outside)] at hit
  exact of_decide_eq_true (List.all_eq_true.mp ok i (List.mem_range.mpr inside)) hit

-- Check the two graphs from the actual entry pair, independent of
-- numeric PC correspondence. Fuel limits relation search, never runs.
def route (l r : Words) (i j k q : Nat) (fuel := 1024) (splits := 10) :=
  decide (k < l.length ∧ q < r.length) &&
  uniqueReturn (endAt r q) q &&
  Route.visit (endAt l k) (endAt r q) splits fuel [] [⟨i,j,.shared⟩]

theorem transfer {e s w u fuel splits}
    (ok : route l r i j k q fuel splits = true)
    (boundary : ∀ op, fetch l k = some op → stopped k op)
    (run : Edit.Runs l e i s w k u) :
    ∃ v, Edit.Runs r e j s w q v ∧ Route.Bank u v := by
  simp only [route,Bool.and_eq_true,decide_eq_true_eq] at ok
  obtain ⟨⟨⟨left,right⟩,unique⟩,checked⟩ := ok
  have capped : Edit.Runs (endAt l k) e i s w k u := by
    refine mapSteps ?_ run
    intro pc op code live
    by_cases eq : k = pc
    · subst pc; exact False.elim (live (boundary op code))
    rwa [elsewhere l eq]
  obtain ⟨R,_,init,all⟩ := Route.closed checked
  have stable : Route.Closed (endAt l k) (endAt r q) R :=
    fun key h => (all key h).resolve_left (by simp)
  have start := stable _ (init _ (List.mem_singleton_self _)) s s (Route.same s)
  obtain ⟨pc,v,ran,exit,bank⟩ := Route.ret stable capped start (marked left)
  have atEnd := onlyReturn unique exit
  subst pc
  refine ⟨v,mapSteps ?_ ran,bank⟩
  intro pc op code live
  by_cases eq : q = pc
  · subst pc
    rw [marked right] at code
    cases code
    exact False.elim (live (fun _ _ => ⟨rfl,rfl⟩))
  rwa [elsewhere r eq] at code

#print axioms transfer

open Laser.Portable Path

-- Offer the changed state to the postcondition. A client that relies
-- on flags must supply a stronger relation or check the path anew.
theorem redirect {l r : Words} {i j k q fuel splits e s}
    {post : State → Writes → Prop}
    (ok : route l r i j k q fuel splits = true)
    (boundary : ∀ op, fetch l k = some op → stopped k op)
    (exit : Exit.checked r [q] (.cut q))
    (keep : ∀ {u v w}, Route.Bank u v → post u w → post v w)
    (old : Reaches l [k] e i s (fun last u w => last = .cut k ∧ post u w)) :
    Reaches r [q] e j s (fun last v w => last = .cut q ∧ post v w) := by
  obtain ⟨_,_,w,_,run,rfl,done⟩ := old
  obtain ⟨v,moved,bank⟩ := transfer ok boundary run
  exact ⟨_,v,w,exit,moved,rfl,keep bank done⟩

#print axioms redirect
end ArmBlock.Fragment
