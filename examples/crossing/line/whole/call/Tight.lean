-- @ref LLP 0050.001.008#second-review
import Second
import StepsToReturn
open ArmBlock ArmBlock.Link Laser.Portable Cascade

-- A second client demands an input-independent bound in addition to
-- the selected entry and the same complete caller result.
def Tight (n : Nat) :=
  FitsBudget peer1 2 n ∧ viaTo peer1 = true ∧
    ∀ (s : State), s.r 2 = 508 → s.result = none → ReturnLink s →
      ∃ t, Run caller linkedEntries 2032 area (start s) t ∧ t.mem = expected s id

theorem tight (n : Nat) : Tight n ↔ FitsBudget peer1 2 n := by
  refine ⟨fun h => h.1,fun cost => ⟨cost,demand,?_⟩⟩
  intro s p free lr
  obtain ⟨_,_,_,_,_,path⟩ := selected s p free lr
  exact path

#print axioms tight
