import SShape.Split.Values.Relatives
import SShape.Split.Values.PinsFacts

-- @ref LLP 0002.003#34-producers — derive the local mapped PCs needed by value composition, independently of other rows.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

def GraphAfter (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop :=
  ∃ next ∈ (demand index).next, source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next) ∧
    target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next)

def RootAfter (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop :=
  (demand index).next = [] ∧ source.machine.pc = run.target.machine.x 30 ∧
    target.machine.pc = run.target.machine.x 30 ∧ target.machine.x 30 = run.target.machine.x 30

theorem last_source : Certificate.source 4418 = .branchReg 30 true := by decide +kernel

theorem data_nonterminal (index : Nat) (bound : index < 4419) (instruction : Instr)
    (actual : Certificate.source index = instruction) (data : STune.Checker.internal instruction = true) : index+1 < 4419 := by
  by_cases inside : index+1 < 4419
  · exact inside
  · have final : index = 4418 := by omega
    rw [final,last_source] at actual
    rw [←actual] at data
    contradiction

theorem data_successors (index : Nat) (bound : index < 4419) (instruction : Instr)
    (actual : Certificate.source index = instruction) (data : STune.Checker.internal instruction = true) :
    (demand index).next = [index+1] := by
  have checked := (site_facts index bound).edges
  rw [actual] at checked
  have inside := data_nonterminal index bound instruction actual data
  cases instruction <;> simp only [STune.Checker.internal] at data <;> try contradiction
  all_goals
    simpa only [directNext,inside,↓reduceIte,decide_eq_true_eq] using checked

theorem direct_coordinate (base : Addr) (index : Nat) (offset : Addr)
    (aligned : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0) :
    (base+BitVec.ofNat 64 (4*index))+offset =
      base+BitVec.ofNat 64 (4*((BitVec.ofNat 64 (4*index)+offset).toNat/4)) := by
  have restored : (BitVec.ofNat 64 (4*index)+offset).toNat =
      4*((BitVec.ofNat 64 (4*index)+offset).toNat/4) := by omega
  have bits := congrArg (BitVec.ofNat 64) restored
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq] at bits
  rw [BitVec.add_assoc]
  exact congrArg (fun value => base+value) bits

theorem graph_data (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (ordinary : special index = false) (instruction : Instr)
    (actual : Certificate.source index = instruction) (data : STune.Checker.internal instruction = true) :
    GraphAfter run index (Word.exec instruction source) (Word.exec (Checker.relocated index) target) := by
  have nextBound := data_nonterminal index bound instruction actual data
  have kept := ((site_facts index bound).ordinary ordinary).1
  have targetData : STune.Checker.internal (Checker.relocated index) = true := by
    unfold Checker.relocated
    rw [actual]
    cases instruction <;> simp only [STune.Checker.internal] at data <;> try contradiction
    all_goals first | rfl | (cases ‹Bool› <;> rfl)
  refine ⟨index+1,?_,?_,?_⟩
  · rw [data_successors index bound instruction actual data]
    simp
  · change (Arm64.exec instruction source.machine).pc = _
    rw [STune.Split.Values.sequential_pc instruction source.machine data,pair.sourcePC,STune.Split.Values.advance]
  · change (Arm64.exec (Checker.relocated index) target.machine).pc = _
    rw [STune.Split.Values.sequential_pc _ target.machine targetData,pair.targetPC]
    exact Links.sequential run.a.imageBase index bound kept

theorem graph_branch (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (link : Bool) (offset : Addr)
    (actual : Certificate.source index = .branch link offset) :
    GraphAfter run index (Word.exec (.branch link offset) source) (Word.exec (Checker.relocated index) target) := by
  have edges := (site_facts index bound).edges
  rw [actual] at edges
  have nexts : (demand index).next = [(BitVec.ofNat 64 (4*index)+offset).toNat/4] := of_decide_eq_true edges
  let next := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have member : next ∈ (demand index).next := by rw [nexts]; simp [next]
  have nextBound := (site_facts index bound).bounds next member
  have alignment := branch_alignment index bound
  rw [actual] at alignment
  have aligned : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 := of_decide_eq_true alignment
  have left := direct_coordinate run.a.imageBase index offset aligned
  refine ⟨next,member,?_,?_⟩
  · change source.machine.pc+offset = _
    rw [pair.sourcePC]
    exact left
  · unfold Checker.relocated
    rw [actual]
    change target.machine.pc+Certificate.displacement index offset = _
    rw [pair.targetPC]
    exact relocated_coordinate run.a.imageBase index next offset nextBound left

end SShape.Split.Values
