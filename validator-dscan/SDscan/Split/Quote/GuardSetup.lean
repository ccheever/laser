import SDscan.Split.Quote.BranchFetch

/-! [inferred] The initial vector guard and setup use one initialized frame
word. Cursor and logical limit remain unchanged, and the setup installs all
three delimiter constants before the first Q load.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — justify the actual 4392-to-4398 entry.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def ready : List Arm64.Instr := vectorPath [4392,4393,4394,4395,4396,4397]

theorem ready_guard (s : Arm64.State) (inside : s.x 11 < s.x 9) :
    execList ready s = execList setup {s with flags := quoteFlags (s.x 11) (s.x 9),pc := s.pc+8} := by
  have ge : (s.x 9).ule (s.x 11) = false := by
    simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not,BitVec.le_def,BitVec.lt_def] at inside ⊢
    omega
  simp +instances [ready,setup,vectorPath,vector,regions,execList,exec_sub,stackOperand,condition2,ge,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,BitVec.add_assoc]

theorem ready_frame (s : Arm64.State) (inside : s.x 11 < s.x 9) :
    (execList ready s).mem = s.mem ∧ (execList ready s).sp = s.sp ∧
    (execList ready s).pc = s.pc+24 ∧
    (execList ready s).x 1 = sourcePointer s ∧
    (∀ r : Fin 31, r.val ≠ 1 → (execList ready s).x r = s.x r) ∧
    (∀ r : Fin 32, r.val ∉ [1,2,3] → (execList ready s).v r = s.v r) := by
  rw [ready_guard s inside]
  refine ⟨rfl,rfl,?_,rfl,?_,?_⟩
  · change s.pc+8+4+4+4+4 = s.pc+24
    bv_omega
  · intro r different
    change (if r.val = 1 then _ else s.x r) = s.x r
    rw [if_neg different]
  · intro r different
    have one : r.val ≠ 1 := by simp_all
    have two : r.val ≠ 2 := by simp_all
    have three : r.val ≠ 3 := by simp_all
    change (if r.val = 3 then _ else if r.val = 2 then _ else if r.val = 1 then _ else s.v r) = s.v r
    simp only [one,two,three,ite_false]

theorem ready_constants (s : Arm64.State) (inside : s.x 11 < s.x 9) :
    (execList ready s).v 1 = splat 34 ∧ (execList ready s).v 2 = splat 92 ∧
      (execList ready s).v 3 = splat 10 := by
  rw [ready_guard s inside]
  exact setup_constants _

theorem ready_readOnly : ready.all readOnly = true := by decide +kernel

theorem ready_safe (s : FragmentV1Machine.State)
    (permission : AccessAllowed s ⟨true,s.machine.x 6+0x47c8,8⟩) : Word.Safe ready s := by
  simp +instances [ready,vectorPath,vector,regions,Word.Safe,Lower.accesses,Word.exec,
    FragmentV1Machine.written,Arm64.Conformance.stores,Arm64.address,Arm64.writeback,
    Arm64.Size.bytes,Arm64.State.read,Arm64.State.readX,Arm64.State.write,
    Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.execAdd]
  exact permission

theorem ready_at (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*4392))
    (inside : s.machine.x 11 < s.machine.x 9) : At [4392,4393,4394,4395,4396,4397] s := by
  have ge : (s.machine.x 9).ule (s.machine.x 11) = false := by
    simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not,BitVec.le_def,BitVec.lt_def] at inside ⊢
    omega
  simp +instances [At,vector,regions,Word.exec,exec_sub,stackOperand,condition2,ge,pc,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,BitVec.add_assoc]

theorem ready_fetched (s : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) s)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*4392))
    (inside : s.machine.x 11 < s.machine.x 9)
    (permission : AccessAllowed s ⟨true,s.machine.x 6+0x47c8,8⟩) :
    Word.Decodes ready s ∧ Word.InCode (after 2).toArtifact ready s := by
  apply vector_fetch _ s runtime (ready_safe s permission) (ready_at s pc inside)
  intro i member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> constructor <;> decide

#print axioms ready_fetched
end SDscan.Split.Quote
