import SShape.Split.Values.ControlBase
import SShape.Split.Values.MemoryFacts

-- @ref LLP 0002.003#34-producers — identify actual branch tests from live values and transport saved returns.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

abbrev machineTest := STune.Split.Values.machineTest
abbrev branchOffset := STune.Split.Values.branchOffset
abbrev isConditional := STune.Split.Values.isConditional

theorem branch_read (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (bound : index < 4419) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (r : Reg) (ordinary : r.toNat ≠ 30) (used : Checker.subset (SPromote.Static.register r) (demand index).uses = true) :
    source.machine.readX r = target.machine.readX r := by
  by_cases physical : r.toNat < 31
  · apply register_input run index source target bound equal r physical ordinary
    exact List.contains_iff_mem.mp (List.all_eq_true.mp used r.toNat (by simp [SPromote.Static.register,physical]))
  · simp [State.readX,physical]

theorem test_equal (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (bound : index < 4419) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (instruction : Instr) (actual : Certificate.source index = instruction) :
    machineTest instruction source.machine = machineTest instruction target.machine := by
  have pins := memory_pins index bound
  have form := (site_facts index bound).form
  rw [actual] at pins form
  cases instruction with
  | branchCond code off =>
    have used : 32 ∈ (demand index).uses := of_decide_eq_true pins
    have flags := equal.flags (List.mem_filter.mpr ⟨(site_facts index bound).uses 32 used,by decide⟩)
    simp only [machineTest,STune.Split.Values.machineTest,flags]
  | compareBranch width nonzero r off =>
    have read := branch_read run index source target bound equal r (of_decide_eq_true form) pins
    simp only [machineTest,STune.Split.Values.machineTest,State.read,read]
  | testBranch nonzero r bit off =>
    have read := branch_read run index source target bound equal r (of_decide_eq_true form) pins
    simp only [machineTest,STune.Split.Values.machineTest,read]
  | _ => rfl

theorem graph_conditional (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (ordinary : special index = false)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (instruction : Instr) (offset : Addr) (actual : Certificate.source index = instruction)
    (conditional : isConditional instruction = true) (relative : branchOffset instruction = some offset) :
    GraphAfter run index (Word.exec instruction source) (Word.exec (Checker.relocated index) target) := by
  have edges := (site_facts index bound).edges
  rw [actual] at edges
  have nexts : (demand index).next = [index+1,(BitVec.ofNat 64 (4*index)+offset).toNat/4] := by
    cases instruction <;> simp only [isConditional,STune.Split.Values.isConditional] at conditional <;> try contradiction
    all_goals
      cases Option.some.inj relative
      exact of_decide_eq_true edges
  have alignment := branch_alignment index bound
  rw [actual] at alignment
  have aligned : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 := by
    cases instruction <;> simp only [isConditional,STune.Split.Values.isConditional] at conditional <;> try contradiction
    all_goals
      cases Option.some.inj relative
      exact of_decide_eq_true alignment
  have tests := test_equal run index source target bound equal instruction actual
  obtain ⟨taken,sourceTest⟩ : ∃ taken, machineTest instruction source.machine = some taken := by
    cases instruction <;> simp only [isConditional,STune.Split.Values.isConditional] at conditional <;> first | contradiction | exact ⟨_,rfl⟩
  have targetRelative : branchOffset (Checker.relocated index) = some (Certificate.displacement index offset) := by
    unfold Checker.relocated
    rw [actual]
    cases instruction <;> simp only [isConditional,STune.Split.Values.isConditional] at conditional <;> try contradiction
    all_goals cases Option.some.inj relative; rfl
  have targetTest : machineTest (Checker.relocated index) target.machine = some taken := by
    have same : machineTest (Checker.relocated index) target.machine = machineTest instruction target.machine := by
      unfold Checker.relocated
      rw [actual]
      cases instruction <;> simp only [isConditional,STune.Split.Values.isConditional] at conditional <;> first | contradiction | rfl
    rw [same,←tests]
    exact sourceTest
  have sourcePC := STune.Split.Values.conditional_pc instruction source.machine offset taken relative sourceTest
  have targetPC := STune.Split.Values.conditional_pc (Checker.relocated index) target.machine
    (Certificate.displacement index offset) taken targetRelative targetTest
  cases taken with
  | false =>
    have member : index+1 ∈ (demand index).next := by rw [nexts]; simp
    have nextBound := (site_facts index bound).bounds (index+1) member
    have kept := ((site_facts index bound).ordinary ordinary).1
    refine ⟨index+1,member,?_,?_⟩
    · change (Arm64.exec instruction source.machine).pc = _
      rw [sourcePC,pair.sourcePC]
      exact STune.Split.Values.advance run.a.imageBase index
    · change (Arm64.exec (Checker.relocated index) target.machine).pc = _
      rw [targetPC,pair.targetPC]
      exact Links.sequential run.a.imageBase index bound kept
  | true =>
    let next := (BitVec.ofNat 64 (4*index)+offset).toNat/4
    have member : next ∈ (demand index).next := by rw [nexts]; simp [next]
    have nextBound := (site_facts index bound).bounds next member
    have left := direct_coordinate run.a.imageBase index offset aligned
    refine ⟨next,member,?_,?_⟩
    · change (Arm64.exec instruction source.machine).pc = _
      rw [sourcePC,pair.sourcePC]
      exact left
    · change (Arm64.exec (Checker.relocated index) target.machine).pc = _
      rw [targetPC,pair.targetPC]
      exact relocated_coordinate run.a.imageBase index next offset nextBound left

theorem return_control (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (returns : Monitor.Return run.a (run.target.machine.x 30) (.branchReg 30 true) source) :
    GraphAfter run index (Word.exec (.branchReg 30 true) source) (Word.exec (.branchReg 30 true) target) ∨
      RootAfter run index (Word.exec (.branchReg 30 true) source) (Word.exec (.branchReg 30 true) target) := by
  simp only [Monitor.Return,↓reduceIte,pair_source_index run index source target pair bound] at returns
  rcases returns with root | ⟨next,member,coordinate⟩
  · have host := tagged_host run _ _ pair.link root.1
    exact Or.inr ⟨root.2,root.1,host,host⟩
  · have mapped := tagged_coordinate run _ _ next ((site_facts index bound).bounds next member) pair.link coordinate
    exact Or.inl ⟨next,member,coordinate,mapped⟩

end SShape.Split.Values
