import SDscan.Split.Quote.PathCertificate
import SDscan.Split.Quote.Source

/-! [inferred] The classifier, nonzero branch and hit suffix form one actual
fetched and safe path. All run monitors share its single computed final state.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose the complete first-hit machine path.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def probeHit : List Arm64.Instr := classify++[vector 4407]++hit

theorem probe_hit_path (a : EntryInput) (initial : FragmentV1Machine.State)
    (input : initial.entry.input = a)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) initial)
    (pc : initial.machine.pc = initial.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (quote : initial.machine.v 1 = splat 34) (escape : initial.machine.v 2 = splat 92)
    (lf : initial.machine.v 3 = splat 10)
    (permission : AccessAllowed initial ⟨true,initial.machine.x 1+initial.machine.x 11,16⟩)
    (short : blockBoundary (initial.machine.mem.readLE (initial.machine.x 1+initial.machine.x 11) 16) < 16)
    (inside : initial.machine.x 11+BitVec.ofNat 64 (blockBoundary (initial.machine.mem.readLE
      (initial.machine.x 1+initial.machine.x 11) 16)) < initial.machine.x 9) :
    Nonempty (PathCertificate a probeHit initial) := by
  have cs := classify_safe initial permission
  have cf := classify_fetched initial runtime pc permission
  have frame := classify_frame initial.machine
  have value := classify_mask initial.machine quote escape lf
  have nonzero : mask (initial.machine.mem.readLE (initial.machine.x 1+initial.machine.x 11) 16) ≠ 0#64 := by
    intro zero
    have equal := (blockBoundary_zero _).mp zero
    omega
  let c := Word.execute classify initial
  have cMachine : c.machine = execList classify initial.machine := Word.execute_machine _ _
  have cRuntime := runtime_execute (after 2) classify initial runtime cs
  have cPC : c.machine.pc = c.entry.input.imageBase+BitVec.ofNat 64 (4*4407) := by
    change (execList classify initial.machine).pc = initial.entry.input.imageBase+BitVec.ofNat 64 (4*4407)
    rw [frame.2.2.2.1,pc]
    change (initial.entry.input.imageBase+BitVec.ofNat 64 (4*4398))+36 = _
    bv_omega
  have nz : c.machine.x 0 ≠ 0#64 := by rw [cMachine,value]; exact nonzero
  have cx1 : c.machine.x 1 = initial.machine.x 1 := by rw [cMachine]; exact frame.2.2.2.2.1 1 (by decide) (by decide)
  have cx11 : c.machine.x 11 = initial.machine.x 11 := by rw [cMachine]; exact frame.2.2.2.2.1 11 (by decide) (by decide)
  have cx9 : c.machine.x 9 = initial.machine.x 9 := by rw [cMachine]; exact frame.2.2.2.2.1 9 (by decide) (by decide)
  have cWide : AccessAllowed c ⟨true,c.machine.x 1+c.machine.x 11,16⟩ := by
    rw [cx1,cx11]
    apply (allowed_readOnly classify (by
      have checked : classify.all readOnly = true := by decide +kernel
      exact List.all_eq_true.mp checked) initial _).mpr
    exact permission
  have testSafe : Word.Safe [vector 4407] c := by simp [Word.Safe,vector,regions,Lower.accesses]
  have testFetched : Word.Decodes [vector 4407] c ∧ Word.InCode (after 2).toArtifact [vector 4407] c := by
    apply vector_fetch [4407] c cRuntime testSafe
    · exact ⟨cPC,trivial⟩
    · intro i member
      have equal : i = 4407 := by simpa using member
      subst i
      constructor <;> decide
  let b := Word.exec (vector 4407) c
  have branch : b.machine = {c.machine with pc := c.machine.pc+20} := nonzero_branch c.machine nz
  have bPC : b.machine.pc = b.entry.input.imageBase+BitVec.ofNat 64 (4*4412) := by
    change b.machine.pc = c.entry.input.imageBase+BitVec.ofNat 64 (4*4412)
    rw [branch,cPC]
    change (c.entry.input.imageBase+BitVec.ofNat 64 (4*4407))+20 = _
    bv_omega
  have bWide : AccessAllowed b ⟨true,b.machine.x 1+b.machine.x 11,16⟩ := by
    rw [branch]
    have ro : ∀ instruction ∈ [vector 4407], readOnly instruction = true := by
      have check : [vector 4407].all readOnly = true := by decide +kernel
      exact List.all_eq_true.mp check
    apply (allowed_readOnly [vector 4407] ro c _).mpr
    exact cWide
  have distance : (((b.machine.x 0).reverse.clz >>> 2)).toNat < 16 := by
    rw [branch,cMachine,value,blockBoundary_distance]
    exact short
  have bInside : b.machine.x 11+((b.machine.x 0).reverse.clz >>> 2) < b.machine.x 9 := by
    rw [branch,cx11,cx9,cMachine,value,mask_distance_value]
    exact inside
  have bs := hit_safe b bWide distance
  have bf := hit_fetched b (cRuntime.after _ testSafe.1) bPC bInside bWide distance
  have decoded : Word.Decodes probeHit initial := by
    rw [probeHit,Word.decodes_append,Word.decodes_append]
    exact ⟨⟨cf.1,testFetched.1⟩,by simpa only [Word.execute_append,Word.execute,c,b] using bf.1⟩
  have safe : Word.Safe probeHit initial := by
    rw [probeHit,Word.safe_append,Word.safe_append]
    exact ⟨⟨cs,testSafe⟩,by simpa only [Word.execute_append,Word.execute,c,b] using bs⟩
  have inCode : Word.InCode (after 2).toArtifact probeHit initial := by
    rw [probeHit,Word.inCode_append,Word.inCode_append]
    exact ⟨⟨cf.2,testFetched.2⟩,by simpa only [Word.execute_append,Word.execute,c,b] using bf.2⟩
  apply path_certificate a probeHit initial input runtime decoded safe inCode
  · have checked : probeHit.all reservedCheck = true := by decide +kernel
    intro instruction member
    exact reservedCheck_sound instruction (List.all_eq_true.mp checked instruction member)
  · decide +kernel

#print axioms probe_hit_path
end SDscan.Split.Quote
