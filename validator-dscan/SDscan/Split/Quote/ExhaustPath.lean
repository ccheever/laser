import SDscan.Split.Quote.AdvancePath
import SDscan.Split.Quote.ClassifierHit

/-! [inferred] Certify both physical routes to the exhausted join. Neither
route executes the scalar byte load at 4417 when the hit is beyond the limit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — fetch every actual exhaustion branch and exclude the zero holes.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem hit_guard_at (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4412)) :
    At [4412,4413,4414,4415,4416] state := by
  simp +instances [At,vector,regions,Word.exec,Arm64.execBit,Arm64.execAdd,
    Arm64.State.write,Arm64.State.writeX,pc,BitVec.add_assoc]

theorem hit_guard_fetched (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4412)) :
    TargetPath hitGuard state := by
  have safe := hit_guard_safe state
  have fetched : Word.Decodes hitGuard state ∧ Word.InCode (after 2).toArtifact hitGuard state := by
    apply vector_fetch _ state runtime safe (hit_guard_at state pc)
    have checked : [4412,4413,4414,4415,4416].all (fun i => decide (4392 ≤ i ∧ i < 4423)) = true := by decide +kernel
    intro i member
    exact of_decide_eq_true (List.all_eq_true.mp checked i member)
  exact targetPath_of_checked hitGuard state fetched.1 safe fetched.2 (by decide +kernel)

theorem classifier_test_path (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (permission : FragmentV1Machine.AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩) :
    TargetPath (classify++[vector 4407]) state := by
  have cs := classify_safe state permission
  have cf := classify_fetched state runtime pc permission
  let c := Word.execute classify state
  have cPC : c.machine.pc = c.entry.input.imageBase+BitVec.ofNat 64 (4*4407) := by
    change (execList classify state.machine).pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4407)
    rw [(classify_frame state.machine).2.2.2.1,pc]
    bv_omega
  have safe : Word.Safe [vector 4407] c := by simp [Word.Safe,vector,regions,Lower.accesses]
  have fetched : Word.Decodes [vector 4407] c ∧ Word.InCode (after 2).toArtifact [vector 4407] c := by
    apply vector_fetch [4407] c (runtime_execute (after 2) classify state runtime cs) safe
    · exact ⟨cPC,trivial⟩
    · intro i member
      have eq : i = 4407 := by simpa using member
      subst i
      constructor <;> decide
  apply targetPath_of_checked
  · exact (Word.decodes_append _ _ state).mpr ⟨cf.1,fetched.1⟩
  · exact (Word.safe_append _ _ state).mpr ⟨cs,safe⟩
  · exact (Word.inCode_append (after 2).toArtifact _ _ state).mpr ⟨cf.2,fetched.2⟩
  · decide +kernel

theorem nonzero_exhaust_path (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (permission : FragmentV1Machine.AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩)
    (nonzero : (execList classify state.machine).x 0 ≠ 0#64) :
    TargetPath (classify++[vector 4407]++hitGuard) state := by
  have first := classifier_test_path state runtime pc permission
  let b := Word.execute (classify++[vector 4407]) state
  have branch : b.machine = {execList classify state.machine with pc := (execList classify state.machine).pc+20} := by
    rw [show b.machine = execList (classify++[vector 4407]) state.machine from Word.execute_machine _ _,
      execList_append,execList_cons,execList_nil,nonzero_branch _ nonzero]
  have bPC : b.machine.pc = b.entry.input.imageBase+BitVec.ofNat 64 (4*4412) := by
    change b.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4412)
    rw [branch,(classify_frame state.machine).2.2.2.1,pc]
    bv_omega
  exact first.append _ _ state (hit_guard_fetched b (first.runtime _ _ runtime) bPC)

theorem zero_exhaust_path (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (permission : FragmentV1Machine.AccessAllowed state ⟨true,state.machine.x 1+state.machine.x 11,16⟩)
    (zero : (execList classify state.machine).x 0 = 0#64)
    (done : state.machine.x 9 ≤ state.machine.x 11+16) :
    TargetPath (classify++advance++[vector 4411]) state := by
  have first := probe_advance_path state runtime pc permission zero
  let b := Word.execute (classify++advance) state
  have bPC : b.machine.pc = b.entry.input.imageBase+BitVec.ofNat 64 (4*4411) := by
    change (execList (classify++advance) state.machine).pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4411)
    rw [execList_append,zero_advance _ zero,
      (classify_frame state.machine).2.2.2.2.1 11 (by decide) (by decide),
      (classify_frame state.machine).2.2.2.2.1 9 (by decide) (by decide)]
    rw [if_neg (by intro h; have := BitVec.lt_def.mp h; have := BitVec.le_def.mp done; omega),
      (classify_frame state.machine).2.2.2.1,pc]
    bv_omega
  have safe : Word.Safe [vector 4411] b := by simp [Word.Safe,vector,regions,Lower.accesses]
  have fetched : Word.Decodes [vector 4411] b ∧ Word.InCode (after 2).toArtifact [vector 4411] b := by
    apply vector_fetch [4411] b (first.runtime _ _ runtime) safe
    · exact ⟨bPC,trivial⟩
    · intro i member
      have eq : i = 4411 := by simpa using member
      subst i
      constructor <;> decide
  have last := targetPath_of_checked [vector 4411] b fetched.1 safe fetched.2 (by decide +kernel)
  exact first.append _ _ state last

#print axioms zero_exhaust_path
#print axioms nonzero_exhaust_path
end SDscan.Split.Quote
