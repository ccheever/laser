import STune.Split.Values.PCTransport

/-!
[inferred] RET selects either a checked caller continuation or the external
host. The bounded origin relation determines the corresponding tuned address.
-- @ref LLP 0002.003#34-producers — close mapped PC transport on actual saved returns.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal

theorem return_control (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (next : Option Instr) (bound : index < 6027)
    (actual : Certificate.source index = .branchReg 30 true) (selection : next = Certificate.selected index)
    (flow : FlowValid index)
    (returns : SourceReads.ReturnPrimitive run.a (run.target.machine.x 30) (.branchReg 30 true) source) :
    GraphStep run index (Word.exec (.branchReg 30 true) source) (optional next target) ∨
      RootStep run index (Word.exec (.branchReg 30 true) source) (optional next target) := by
  have chosen := kind_return index 30 true next actual selection flow.kind
  rw [chosen]
  simp only [SourceReads.ReturnPrimitive,↓reduceIte,pair_source_index run index source target pair bound] at returns
  rcases returns with root | ⟨next,member,sourceCoordinate⟩
  · have targetHost := tagged_host run (source.machine.x 30) (target.machine.x 30) pair.link root.1
    apply Or.inr
    refine ⟨actual,root.2,root_exit index root.2 actual,?_,?_,?_⟩
    · change source.machine.x 30 = _
      exact root.1
    · change target.machine.x 30 = _
      exact targetHost
    · change target.machine.x 30 = _
      exact targetHost
  · have targetCoordinate := tagged_coordinate run (source.machine.x 30) (target.machine.x 30)
      next (flow.bounds next member) pair.link sourceCoordinate
    exact Or.inl ⟨next,member,sourceCoordinate,targetCoordinate⟩

theorem local_control (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values result : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (instruction : Instr) (next : Option Instr) (bound : index < 6027)
    (actual : Certificate.source index = instruction) (selection : next = Certificate.selected index)
    (extra : extraSite index = true) (flow : FlowValid index) (guards : rowGuardSafe index values = true)
    (returns : SourceReads.ReturnPrimitive run.a (run.target.machine.x 30) instruction source)
    (checked : Replay.step index instruction next values = some result) :
    GraphStep run index (Word.exec instruction source) (optional next target) ∨
      RootStep run index (Word.exec instruction source) (optional next target) := by
  have forms := extra_forms index instruction next actual selection extra
  by_cases data : Checker.internal instruction = true
  · exact Or.inl (graph_data run index source target pair instruction next bound actual selection flow data)
  · cases instruction with
    | branch link offset => exact Or.inl (graph_branch run index source target pair link offset next actual selection flow)
    | branchCond condition offset | compareBranch width nonzero register offset | testBranch nonzero register bit offset =>
      rw [Replay.conditional_eq index _ next values rfl] at checked
      exact Or.inl (graph_conditional run index source target pair values result meaning _ offset next actual selection
        forms.1 forms.2.1 flow guards rfl rfl checked)
    | branchReg rn returned =>
      have parts : rn = 30 ∧ returned = true := of_decide_eq_true forms.1
      rcases parts with ⟨rfl,rfl⟩
      exact return_control run index source target pair next bound actual selection flow returns
    | _ => exact False.elim (data rfl)

#print axioms local_control
end STune.Split.Values
