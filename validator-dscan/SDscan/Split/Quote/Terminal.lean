import SDscan.Split.Quote.ContextBoundary
import SDscan.Split.Quote.Future
import SDscan.Split.Quote.Outcome

/-! [inferred] The last instruction of a returning source path is a control
instruction: every noncontrol word advances to an in-image successor. Its
target step preserves the final observation registers and ABI inputs even
when scratch values remain different at the host return.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finish contextual replay at the actual host PC.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure FutureResult (run : Run 2) (s t : FragmentV1Machine.State) (future : Future run s) where
  code : List Arm64.Instr
  path : TargetPath code t
  registers : RegisterAgree 0 (Word.execute future.code s).machine (Word.execute code t).machine
  memory : CommonMemory run.a (Word.execute future.code s).machine.mem (Word.execute code t).machine.mem
  ghosts : (Word.execute future.code s).initialized = (Word.execute code t).initialized

theorem noncontrol_next (i : Nat) (no : control (Dead.code i) = false) : Dead.next i = [i+1] := by
  unfold Dead.next
  generalize actual : Dead.code i = instruction at no ⊢
  cases instruction <;> first | rfl | simp [control] at no

theorem noncontrol_pc (instruction : Arm64.Instr) (no : control instruction = false) (state : Arm64.State) :
    (Arm64.exec instruction state).pc = state.pc+4 := by
  cases instruction <;> first | rfl | simp [control] at no

theorem last_control (run : Run 2) (i : Nat) (s t : FragmentV1Machine.State)
    (future : Future run s) (boundary : ContextBoundary run i s t)
    (last : future.code = [Dead.code i]) : control (Dead.code i) = true := by
  apply Classical.byContradiction
  intro no
  have notControl := Bool.eq_false_of_ne_true no
  have successor : i+1 ∈ Dead.next i := by rw [noncontrol_next i notControl]; simp
  have checked := dead_point_checked i boundary.bound
  simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
  have nextBound := (of_decide_eq_true (List.all_eq_true.mp checked.2 (i+1) successor)).1
  have returned := future.returned
  rw [last] at returned
  change (Arm64.exec (Dead.code i) s.machine).pc = run.target.entry.machine.x 30 at returned
  rw [noncontrol_pc _ notControl s.machine,boundary.sourcePC] at returned
  have address : run.a.imageBase+BitVec.ofNat 64 (4*i)+4 = run.a.imageBase+BitVec.ofNat 64 (4*(i+1)) := by
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rw [address] at returned
  have absent := source_point_outside run s (future.entry run s) (i+1) (by simpa [sourceImage] using nextBound)
  have input : s.entry.input = run.a := by rw [future.entry run s]; rfl
  rw [input] at absent
  exact absent returned

theorem terminal_result (run : Run 2) (i : Nat) (s t : FragmentV1Machine.State)
    (future : Future run s) (boundary : ContextBoundary run i s t) (different : i ≠ 3669)
    (last : future.code = [Dead.code i]) : Nonempty (FutureResult run s t future) := by
  have eligible := last_control run i s t future boundary last
  have registers := branch_live (Dead.code i) eligible (Dead.live i) 0 s.machine t.machine
    boundary.registers (live_inputs i boundary.bound) (by intro needed; simp at needed)
    (by intro bit _ needed; simp at needed)
  have noMem : nonMemory (Dead.code i) = true := by
    generalize actual : Dead.code i = instruction at eligible ⊢
    cases instruction <;> simp_all [control,nonMemory]
  have paired := nonMemory_pair run.a 0 (Dead.code i) noMem s t registers boundary.memory boundary.ghosts
  have input : t.entry.input = run.a := by rw [boundary.targetEntry,run.entry.canonical]; rfl
  have pc : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*i) := by
    rw [input,←boundary.registers.pc,boundary.sourcePC]
  have fetched := unchanged_fetched i boundary.bound different t boundary.runtime pc
  have path : TargetPath [Dead.code i] t := ⟨fetched.1,paired.safe,fetched.2,by
    intro instruction member
    have eq : instruction = Dead.code i := by simpa using member
    rw [eq]
    exact (source_decode_reserved i boundary.bound).2⟩
  exact ⟨⟨[Dead.code i],path,by simpa only [last,Word.execute] using paired.registers,
    by simpa only [last,Word.execute] using paired.memory,by simpa only [last,Word.execute] using paired.ghosts⟩⟩

#print axioms terminal_result
end SDscan.Split.Quote
