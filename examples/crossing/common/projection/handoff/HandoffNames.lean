-- @ref LLP 0049.017.014#chunk-contracts
import HandoffView

namespace Handoff
open O2.ISA InPlace ReaderISA ReaderISA.Sample LaserP.Settlement
set_option maxHeartbeats 2000000

-- A placement belongs to an allocation lifetime. Its reply is private
-- to one call. Fix the map before choosing a surviving acquisition.
structure Span where
  left : Nat
  right : Nat
  count : Nat

abbrev Places := Nat → Span
def place (d : Layout) : Span := ⟨d.x,d.y,d.n⟩
def Allowed (tab : Pins.Table) (map : Places) (id : Nat) (p : Span) :=
  ∃ i, id ∈ tab.names i ∧ map i = p

theorem unique {tab : Pins.Table} {map : Places} {id : Nat} {p r : Span}
    (only : Pins.Unique tab) (h : Allowed tab map id p) (g : Allowed tab map id r) : p = r := by
  obtain ⟨i,l,rfl⟩ := h
  obtain ⟨j,r,rfl⟩ := g
  exact congrArg map (only i j id l r)

variable {q : Arm.Graph.Plan} {t : Arm.S} {b : Batch q} {x y : Nat}
  {tab : Pins.Table} {actions : List (Owners.Action Snapshot)} {id : Nat}

-- Carry membership through any legal table history. If another
-- allocation has the same value, its address is still unauthorized.
theorem retain (g : Granted b t x y)
    (path : Pins.Path (startAt (snap b t x y)) actions tab)
    (member : id ∈ tab.names 0) (map : Places) :
    Pins.Valid tab ∧ Accepted b.keys (snap b t x y) ∧
    tab.heap.data 0 = some (snap b t x y) ∧ tab.heap.freed 0 = 0 ∧
    ∀ p, Allowed tab map id p ↔ p = map 0 := by
  let calls := one b.prev (offer b t x y)
  have init : (Owned.execute b.keys calls).storage = issued (snap b t x y) := g.2.2.1
  have root : (Owned.execute b.keys calls).storage.root = some 0 := by rw [init]; rfl
  have now : (Owned.visible (Owned.execute b.keys calls)).current = snap b t x y := by
    rw [Owned.visible,init]; rfl
  have v : Pins.Valid (startAt (snap b t x y)) :=
    Pins.validStart (i:=0) (h:=issued _) rfl (by decide)
  have only := Pins.unique path v Pins.uniqueStart
  have saved := path
  unfold startAt at saved
  rw [← init] at saved
  have proof := acquire Images.scaled root (by decide : seed-1+1 < 2^64) saved member (fun _ => 0)
  dsimp only at proof
  rw [now] at proof
  refine ⟨Pins.safe path v,proof.1,proof.2.1,proof.2.2.1,?_⟩
  intro p
  have bound : Allowed tab map id (map 0) := ⟨0,member,rfl⟩
  exact ⟨fun h => unique only h bound,fun h => h.symm ▸ bound⟩

-- Make the replacement literally the same snapshot and keep both
-- allocations alive at the cut. Its contents cannot justify rebinding.
theorem duplicate (sn : Snapshot) (map : Places) (diff : map 0 ≠ map 1) :
    let tab := ReaderISA.Sample.prev sn sn
    tab.heap.data 0 = some sn ∧ tab.heap.data 1 = some sn ∧
    Allowed tab map (seed+1) (map 0) ∧ ¬Allowed tab map (seed+1) (map 1) := by
  intro tab
  have v : Pins.Valid (startAt sn) := Pins.validStart (i:=0) (h:=issued sn) rfl (by decide)
  have only := Pins.unique (trail sn sn) v Pins.uniqueStart
  have original : Allowed tab map (seed+1) (map 0) := by
    refine ⟨0,?_,rfl⟩
    simp [tab,ReaderISA.Sample.prev,both,Across.two,Pins.pin,Pins.swap,Pins.start,Pins.beginAt,seed]
  exact ⟨rfl,rfl,original,fun h => diff (unique only original h)⟩

#print axioms retain
#print axioms duplicate
end Handoff
