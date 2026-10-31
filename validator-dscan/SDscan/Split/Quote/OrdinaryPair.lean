import SDscan.Split.Quote.MemoryPair
import SDscan.Split.Quote.ADRLive
import SDscan.Split.Quote.Families

/-! [inferred] One unchanged source instruction has one paired target step.
All source families are covered. Loads require source byte scope, and the
post-demand mask requires a checked control-flow edge.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble unchanged contextual execution without target-run premises.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def nonMemory : Instr → Bool
  | .memory .. | .pair .. | .literal .. => false
  | _ => true

theorem nonMemory_events (instruction : Instr) (yes : nonMemory instruction = true) (s : Arm64.State) :
    Lower.accesses instruction s = [] := by cases instruction <;> first | rfl | contradiction

theorem nonMemory_readOnly (instruction : Instr) (yes : nonMemory instruction = true) : readOnly instruction = true := by
  cases instruction <;> first | rfl | contradiction

theorem nonMemory_pair (a : EntryInput) (mask : Nat) (instruction : Instr) (yes : nonMemory instruction = true)
    (s t : FragmentV1Machine.State)
    (registers : RegisterAgree mask (Arm64.exec instruction s.machine) (Arm64.exec instruction t.machine))
    (heap : CommonMemory a s.machine.mem t.machine.mem) (ghosts : s.initialized = t.initialized) :
    MemoryPairResult a mask instruction s t := by
  have ro := nonMemory_readOnly instruction yes
  refine ⟨registers,?_,exec_ghosts instruction s t ghosts ?_,?_⟩
  · change CommonMemory a (Arm64.exec instruction s.machine).mem (Arm64.exec instruction t.machine).mem
    rw [readOnly_memory instruction ro s.machine,readOnly_memory instruction ro t.machine]
    exact heap
  · rw [no_stores instruction ro s.machine,no_stores instruction ro t.machine]
  · refine ⟨?_,trivial⟩
    rw [nonMemory_events instruction yes t.machine]
    simp

theorem family_checked (i : Nat) (bound : i < 4359) : Families.accepted (Dead.code i) = true := by
  have chunkBound : i/64 < 69 := by omega
  have checked := Families.checked ⟨i/64,chunkBound⟩
  unfold Families.chunk at checked
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp checked (i%64) (List.mem_range.mpr offsetBound)
  simpa only [Nat.div_add_mod] using cell

theorem ordinary_pair (a : EntryInput) (i j : Nat) (bound : i < 4359) (next : j ∈ Dead.next i)
    (s t : FragmentV1Machine.State) (same : RegisterAgree (Dead.live i) s.machine t.machine)
    (heap : CommonMemory a s.machine.mem t.machine.mem) (ghosts : s.initialized = t.initialized)
    (regions : s.entry.regions = t.entry.regions) (safe : Word.Safe [Dead.code i] s)
    (scope : ∀ event ∈ Lower.accesses (Dead.code i) s.machine, event.load = true →
      ∀ byte, byte < event.bytes → commonByte a (event.addr+BitVec.ofNat 64 byte)) :
    MemoryPairResult a (Dead.live j) (Dead.code i) s t := by
  by_cases pure : SPromote.PureSound.supported (Dead.code i) = true
  · have checked := (Bool.and_eq_true_iff.mp (LiveCheck.checked i bound)).2
    cases effect : SPromote.Static.effects (Dead.code i) with
    | none => simp [LiveCheck.pure,pure,effect] at checked
    | some summary =>
      have noMem : nonMemory (Dead.code i) = true := by
        generalize actual : Dead.code i = instruction at pure ⊢
        cases instruction <;> simp_all [nonMemory,SPromote.PureSound.supported]
      exact nonMemory_pair a _ _ noMem s t (pure_actual i j bound next summary effect pure _ _ same) heap ghosts
  by_cases branch : control (Dead.code i) = true
  · have noMem : nonMemory (Dead.code i) = true := by
      generalize actual : Dead.code i = instruction at branch ⊢
      cases instruction <;> simp_all [nonMemory,control]
    exact nonMemory_pair a _ _ noMem s t (branch_actual i j bound next branch _ _ same) heap ghosts
  by_cases vector : vectorControl (Dead.code i) = true
  · have noMem : nonMemory (Dead.code i) = true := by
      generalize actual : Dead.code i = instruction at vector ⊢
      cases instruction <;> simp_all [nonMemory,vectorControl]
    exact nonMemory_pair a _ _ noMem s t (vector_actual i j bound next vector _ _ same) heap ghosts
  have family := family_checked i bound
  have pureFalse : SPromote.PureSound.supported (Dead.code i) = false := Bool.eq_false_of_ne_true pure
  have branchFalse : control (Dead.code i) = false := Bool.eq_false_of_ne_true branch
  have vectorFalse : vectorControl (Dead.code i) = false := Bool.eq_false_of_ne_true vector
  simp only [Families.accepted,pureFalse,branchFalse,vectorFalse,Bool.false_or] at family
  generalize actual : Dead.code i = instruction at family ⊢
  cases instruction <;> try contradiction
  case memory load size rt rn mode =>
    have valid : offsetMode mode = true := by cases mode <;> simp_all [offsetMode]
    simpa only [actual] using memory_pair a i j bound next load size rt rn mode valid actual s t same heap ghosts regions safe scope
  case adr page d off =>
    exact nonMemory_pair a _ _ rfl s t (by simpa only [actual] using adr_actual i j bound next page d off actual _ _ same) heap ghosts

#print axioms ordinary_pair
end SDscan.Split.Quote
