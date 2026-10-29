import SShape.Split.Values.ControlMore

-- @ref LLP 0002.003#34-producers — derive only the local control facts needed by the value induction, without importing another shaped row.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point

 theorem regular_control (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (ordinary : special index = false)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (returns : Monitor.Return run.a (run.target.machine.x 30) (Certificate.source index) source) :
    GraphAfter run index (Word.exec (Certificate.source index) source) (Word.exec (Checker.relocated index) target) ∨
      RootAfter run index (Word.exec (Certificate.source index) source) (Word.exec (Checker.relocated index) target) := by
  by_cases internal : STune.Checker.internal (Certificate.source index) = true
  · exact Or.inl (graph_data run index source target pair bound ordinary _ rfl internal)
  cases actual : Certificate.source index <;> simp only [actual,STune.Checker.internal] at internal <;> try contradiction
  case branch link offset => exact Or.inl (graph_branch run index source target pair bound link offset actual)
  case branchCond code offset =>
    exact Or.inl (graph_conditional run index source target pair bound ordinary equal _ offset actual rfl rfl)
  case compareBranch width nonzero r offset =>
    exact Or.inl (graph_conditional run index source target pair bound ordinary equal _ offset actual rfl rfl)
  case testBranch nonzero r bit offset =>
    exact Or.inl (graph_conditional run index source target pair bound ordinary equal _ offset actual rfl rfl)
  case branchReg r ret =>
    have form := (site_facts index bound).form
    rw [actual] at form
    obtain ⟨rfl,rfl⟩ := of_decide_eq_true form
    have relocated : Checker.relocated index = .branchReg 30 true := by unfold Checker.relocated; rw [actual]
    rw [relocated]
    rw [actual] at returns
    exact return_control run index source target pair bound returns

end SShape.Split.Values
