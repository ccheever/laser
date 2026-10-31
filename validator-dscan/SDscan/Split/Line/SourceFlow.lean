import SDscan.Split.Line.Flow
import SDscan.Split.Line.Position

-- @ref LLP 0002.003#34-producers — derive actual source CFG edges while exposing register-return provenance.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def ReturnsAt (run : Run 3) (instruction : Instr) (state : Arm64.State) : Prop :=
  ∀ rn returned, instruction = .branchReg rn returned →
    ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) (state.readX rn)

theorem calls_bounded : demandData.calls.all (fun call => decide (call+1 ≤ 4423)) = true := by decide +kernel

theorem call_bound (call : Nat) (member : call ∈ demandData.calls) : call+1 ≤ 4423 :=
  of_decide_eq_true (List.all_eq_true.mp calls_bounded call member)

theorem successor_bound (index next : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) (edge : next ∈ successors demandData.calls index instruction) : next ≤ 4423 := by
  have checked := demand_checked index bound
  simp only [demandCheck,actual,Bool.and_eq_true] at checked
  have following := List.all_eq_true.mp checked.2.1.2 next edge
  exact of_decide_eq_true (Bool.and_eq_true_iff.mp following).1

theorem actual_next {run trace instruction following rest source}
    (history : History run trace (instruction::following::rest) source)
    (returns : ReturnsAt run instruction source.machine) :
    sourceIndex run (Word.exec instruction source) ∈
      successors demandData.calls (sourceIndex run source) instruction := by
  have current := history.position
  have next := history.next.position
  by_cases indirect : ∃ rn returned, instruction = .branchReg rn returned
  · obtain ⟨rn,returned,rfl⟩ := indirect
    have origin := returns rn returned rfl
    rcases origin with external | ⟨call,member,address⟩
    · have pc : (Word.exec (.branchReg rn returned) source).machine.pc = run.target.entry.machine.x 30 := external
      exact False.elim (host_not_index run _ (by omega) (pc.symm.trans next.2.2))
    · have pc : (Word.exec (.branchReg rn returned) source).machine.pc =
          run.a.imageBase+BitVec.ofNat 64 (4*(call+1)) := address
      have same := index_unique run.a.imageBase _ _ (by omega) (call_bound call member) (next.2.2.symm.trans pc)
      rw [same]
      simp only [successors,List.mem_cons,List.mem_map]
      exact Or.inr ⟨call,member,rfl⟩
  · have ordinary : ∀ rn returned, instruction ≠ .branchReg rn returned := by
      intro rn returned equal
      exact indirect ⟨rn,returned,equal⟩
    obtain ⟨candidate,edge,pc⟩ := flow_nonreturn instruction (sourceIndex run source) run.a.imageBase source.machine
      current.2.2 (source_branch_grid _ current.1 instruction current.2.1) ordinary
    have bound := successor_bound _ candidate current.1 instruction current.2.1 edge
    have same := index_unique run.a.imageBase candidate _ bound (by omega) (pc.symm.trans next.2.2)
    simpa only [same] using edge

theorem actual_final {run trace instruction source} (history : History run trace [instruction] source) :
    4423 ∈ successors demandData.calls (sourceIndex run source) instruction := by
  have current := history.position
  by_cases indirect : ∃ rn returned, instruction = .branchReg rn returned
  · obtain ⟨rn,returned,rfl⟩ := indirect
    exact List.mem_cons_self ..
  · have ordinary : ∀ rn returned, instruction ≠ .branchReg rn returned := by
      intro rn returned equal
      exact indirect ⟨rn,returned,equal⟩
    obtain ⟨candidate,edge,pc⟩ := flow_nonreturn instruction (sourceIndex run source) run.a.imageBase source.machine
      current.2.2 (source_branch_grid _ current.1 instruction current.2.1) ordinary
    have bound := successor_bound _ candidate current.1 instruction current.2.1 edge
    have finished := history.returned
    change (Arm64.exec instruction source.machine).pc = run.target.entry.machine.x 30 at finished
    exact False.elim (host_not_index run candidate bound (finished.symm.trans pc))

#print axioms actual_next
#print axioms actual_final
end SDscan.Split.Line
