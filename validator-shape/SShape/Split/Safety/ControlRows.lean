import SShape.Split.Safety.ControlValues
import SShape.Split.Safety.Prefix

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — follow actual branches, calls, and restored saved links while proving safety locally.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem control_link (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target)
    (control : controlOnly (Certificate.source i) = true) :
    ReturnOrigin run ((Word.exec (Certificate.source i) source).machine.x 30)
      ((Word.exec (Checker.relocated i) target).machine.x 30) := by
  generalize actual : Certificate.source i = instruction at control ⊢
  unfold Checker.relocated
  rw [actual]
  cases instruction <;> simp only [controlOnly] at control <;> first | contradiction | skip
  case branch link off =>
    cases link with
    | false => exact related.heap.link
    | true =>
      refine Or.inr ⟨i,bound,⟨off,actual⟩,?_,?_⟩
      · change (source.machine.writeX 30 (source.machine.pc+4)).x 30 = _
        rw [show (30 : Reg) = Recipe.reg (30 : Fin 31) from rfl,Recipe.write_reg_same]
        rw [related.sourcePC]
        bv_omega
      · change (target.machine.writeX 30 (target.machine.pc+4)).x 30 = _
        rw [show (30 : Reg) = Recipe.reg (30 : Fin 31) from rfl,Recipe.write_reg_same]
        rw [related.targetPC,(normal_recipe i bound normal).2.2.1]
        bv_omega
  all_goals exact related.heap.link

theorem control_heap (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (normal : Normal i) (related : Related run i source target)
    (control : controlOnly (Certificate.source i) = true) :
    Heap run (Word.exec (Certificate.source i) source) (Word.exec (Checker.relocated i) target) := by
  have recipe := normal_recipe i bound normal
  have reserved := target_reserved (Certificate.point i) recipe.2.2.2
  rw [recipe.2.1] at reserved
  apply heap_no_stores run source target _ _ related.heap (source_reserved i bound) reserved _ _
    (control_link run i source target bound normal related control)
  all_goals
    generalize actual : Certificate.source i = instruction at control ⊢
    try simp only [Checker.relocated,actual]
    cases instruction <;> simp only [controlOnly] at control <;> first | contradiction | rfl

theorem branch_next (run : Run) (i j : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (nextBound : j < 4419) (related : Related run i source target)
    (link : Bool) (off : Addr) (actual : Certificate.source i = .branch link off)
    (pc : (Word.exec (Certificate.source i) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    j ∈ Local.next i ∧
      (Word.exec (Checker.relocated i) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) := by
  have sourcePC : (run.a.imageBase+BitVec.ofNat 64 (4*i))+off = run.a.imageBase+BitVec.ofNat 64 (4*j) := by
    simpa only [actual,Word.exec,Arm64.exec,related.sourcePC] using pc
  have destination := relative_index run.a.imageBase i j nextBound off sourcePC
  refine ⟨?_,?_⟩
  · simp only [Local.next,actual,destination,List.mem_singleton]
    omega
  · change (Arm64.exec (Checker.relocated i) target.machine).pc = _
    simp only [Checker.relocated,actual,Arm64.exec,related.targetPC]
    exact relocated_pc run.a.imageBase i j nextBound off sourcePC

theorem conditional_next (run : Run) (i j : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (nextBound : j < 4419) (normal : Normal i) (related : Related run i source target)
    (off : Addr) (predicate : Bool)
    (sourcePC : (Word.exec (Certificate.source i) source).machine.pc =
      if predicate then source.machine.pc+off else source.machine.pc+4)
    (targetPC : (Word.exec (Checker.relocated i) target).machine.pc =
      if predicate then target.machine.pc+Certificate.displacement i off else target.machine.pc+4)
    (successors : Local.next i = [i+1,(BitVec.ofNat 64 (4*i)+off).toNat/4])
    (pc : (Word.exec (Certificate.source i) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    j ∈ Local.next i ∧
      (Word.exec (Checker.relocated i) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) := by
  rw [sourcePC,related.sourcePC] at pc
  rw [targetPC,related.targetPC]
  cases predicate with
  | false =>
    simp only [Bool.false_eq_true,↓reduceIte] at pc ⊢
    have index := sequential_index run.a.imageBase i j bound nextBound pc
    refine ⟨?_,normal_sequential_pc run.a.imageBase i j bound nextBound normal pc⟩
    rw [successors,index]
    simp
  | true =>
    simp only [↓reduceIte] at pc ⊢
    have destination := relative_index run.a.imageBase i j nextBound off pc
    refine ⟨?_,relocated_pc run.a.imageBase i j nextBound off pc⟩
    rw [successors,destination]
    have div : 4*j/4 = j := by omega
    rw [div]
    simp

theorem control_next (run : Run) (i j : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (nextBound : j < 4419) (normal : Normal i) (related : Related run i source target)
    (control : controlOnly (Certificate.source i) = true)
    (pc : (Word.exec (Certificate.source i) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) :
    j ∈ Local.next i ∧
      (Word.exec (Checker.relocated i) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point j) := by
  have form := Local.form_checked i bound
  generalize actual : Certificate.source i = instruction at control form
  cases instruction <;> simp only [controlOnly] at control <;> first | contradiction | skip
  case branch link off => exact branch_next run i j source target bound nextBound related link off actual pc
  case branchCond cond off =>
    have needed : 32 ∈ Local.live i := by
      apply Local.uses_live i 32 bound
      simp [actual,Local.uses,STune.Checker.effects,SPromote.Static.effects,SPromote.Static.normalize,
        SPromote.Static.ordered,SPromote.Static.insert]
    have flags := related.values.2 needed
    apply conditional_next run i j source target bound nextBound normal related off (condition source.machine.flags cond)
      _ _ _ pc
    · simp only [actual,Word.exec,Arm64.exec]
    · simp only [Checker.relocated,actual,Word.exec,Arm64.exec,←flags]
    · simp only [Local.next,actual]
  case compareBranch width nz register off =>
    have physical : register.toNat < 30 := of_decide_eq_true form
    have needed := control_register_live i bound register physical (Or.inl ⟨width,nz,off,actual⟩)
    have read := SPromote.PureSound.read_width (Local.live i) source.machine target.machine related.values related.heap.stack width register false needed
    apply conditional_next run i j source target bound nextBound normal related off (((source.machine.read width register != 0) == nz))
      _ _ _ pc
    · simp only [actual,Word.exec,Arm64.exec]
    · simp only [Checker.relocated,actual,Word.exec,Arm64.exec,←read]
    · simp only [Local.next,actual]
  case testBranch nz register bit off =>
    have physical : register.toNat < 30 := of_decide_eq_true form
    have needed := control_register_live i bound register physical (Or.inr ⟨nz,bit,off,actual⟩)
    have read := SPromote.PureSound.read_input (Local.live i) source.machine target.machine related.values register needed
    apply conditional_next run i j source target bound nextBound normal related off (((source.machine.readX register).getLsbD bit == nz))
      _ _ _ pc
    · simp only [actual,Word.exec,Arm64.exec]
    · simp only [Checker.relocated,actual,Word.exec,Arm64.exec,←read]
    · simp only [Local.next,actual]
  case branchReg register returned =>
    have shape : register = 30 ∧ returned = true := of_decide_eq_true form
    obtain ⟨rfl,rfl⟩ := shape
    rw [actual] at pc
    change source.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*j) at pc
    have targetPC : (Word.exec (Checker.relocated i) target).machine.pc = target.machine.x 30 := by
      simp only [Checker.relocated,actual,Word.exec,Arm64.exec]
      rfl
    rcases related.heap.link with host | ⟨call,callBound,callWord,left,right⟩
    · exact False.elim (source_outside run j (by rw [STune.DecodeFacts.instruction_count]; exact nextBound)
        (pc.symm.trans host.1))
    · have index : j = call+1 := coordinate_unique run.a.imageBase j (call+1) (by omega) (by omega) (pc.symm.trans left)
      refine ⟨?_,?_⟩
      · rw [Local.next,actual]
        apply List.mem_map.mpr
        obtain ⟨off,callActual⟩ := callWord
        exact ⟨call,Local.call_member call callBound off callActual,index.symm⟩
      · rw [targetPC,right,index]

end SShape.Split.Safety
