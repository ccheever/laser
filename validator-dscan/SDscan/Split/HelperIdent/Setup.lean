import SDscan.Split.HelperIdent.Loop

/-! [inferred] Actual entry guard, source-descriptor load and constant setup.
-- @ref LLP 0002.003#34-producers — make the local entry premises explicit before contextual recovery.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SShape.Split.Values.Asm
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def guardCode : List Arm64.Instr := slice 4 2
def descriptorLoad : Arm64.Instr := .memory true .x 1 6 (.offset 8424)
def setupCode : List Arm64.Instr := slice 6 8

def Descriptor (a : EntryInput) (s : FragmentV1Machine.State) : Prop :=
  s.machine.mem.readLE (s.machine.x 6+8424) 8 = a.source ∧
  FragmentV1Machine.AccessAllowed s ⟨true,s.machine.x 6+8424,8⟩

theorem setup_split : setupCode = [descriptorLoad]++constants := by decide +kernel

theorem guard_fields (s : Arm64.State) :
    (Lower.execList guardCode s).pc =
      (if (s.x 10).toNat ≤ (s.x 11).toNat then s.pc+168 else s.pc+8) ∧
    (Lower.execList guardCode s).x = s.x ∧
    (Lower.execList guardCode s).v = s.v ∧
    (Lower.execList guardCode s).mem = s.mem := by
  have code : guardCode = [.addSub .x64 true true 31 11 (.shifted 10 .lsl 0),.branchCond 2 164] := by decide +kernel
  rw [code,Lower.execList_cons,Lower.execList_cons,Lower.execList_nil,cmp_reg_r]
  simp only [Lower.exec_branchCond,and_true]
  rw [show s.readX 11 = s.x 11 from rfl,show s.readX 10 = s.x 10 from rfl]
  by_cases outside : (s.x 10).toNat ≤ (s.x 11).toNat <;> simp [cond2,outside] <;> bv_omega

theorem setup_fields (s : Arm64.State) :
    (Lower.execList setupCode s).x 1 = s.mem.readLE (s.x 6+8424) 8 ∧
    (Lower.execList setupCode s).x 10 = s.x 10 ∧
    (Lower.execList setupCode s).x 11 = s.x 11 ∧
    Constants (Lower.execList setupCode s) ∧
    (Lower.execList setupCode s).mem = s.mem ∧
    (Lower.execList setupCode s).pc = s.pc+32 := by
  have effect := Lower.plainList_effect setupCode (by decide +kernel) s
  refine ⟨?_,?_,?_,?_,effect.1,effect.2⟩
  · simp [setupCode,slice,targetCode,Lower.execList,Lower.movi_value,Arm64.execMemory,Arm64.address,
      Arm64.writeback,State.readX,State.writeX,State.writeV,Arm64.Size.bytes]
  · simp [setupCode,slice,targetCode,Lower.execList,Lower.movi_value,Arm64.execMemory,Arm64.address,
      Arm64.writeback,State.readX,State.writeX,State.writeV,show (10 : Fin 31).val = 10 from rfl]
  · simp [setupCode,slice,targetCode,Lower.execList,Lower.movi_value,Arm64.execMemory,Arm64.address,
      Arm64.writeback,State.readX,State.writeX,State.writeV,show (11 : Fin 31).val = 11 from rfl]
  · rw [setup_split,Lower.execList_append]
    exact constants_ready _

theorem guard_readonly : guardCode.all SShape.Split.Values.Scan.readOnly = true := by decide +kernel
theorem setup_readonly : setupCode.all SShape.Split.Values.Scan.readOnly = true := by decide +kernel

theorem setup_safe (a : EntryInput) (s : FragmentV1Machine.State) (descriptor : Descriptor a s) :
    Word.Safe setupCode s := by
  rw [setup_split]
  change Word.Safe (descriptorLoad::constants) s
  refine ⟨?_,noAccess_safe constants (by decide +kernel) _⟩
  intro event member
  change event ∈ [⟨true,s.machine.x 6+8424,8⟩] at member
  have same := List.mem_singleton.mp member
  subst event
  exact descriptor.2

theorem guard_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+7328) : Word.Located localImage guardCode s := by
  have split : guardCode = slice 4 1 ++ [.branchCond 2 164] := by decide +kernel
  rw [split,Word.located_append]
  refine ⟨slice_located 4 1 (by decide) s (by decide +kernel) pc,?_⟩
  refine ⟨⟨1833,?_,helper_lookup 5 (by decide),?_⟩,trivial⟩
  · rw [local_instruction_count]; decide
  · rw [Word.execute_machine,Recipe.linear_pc _ s.machine (by decide +kernel),pc]
    change s.entry.input.imageBase+7328+4 = s.entry.input.imageBase+7332
    bv_omega

theorem setup_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+7336) : Word.Located localImage setupCode s :=
  slice_located 6 8 (by decide) s (by decide +kernel) pc

#print axioms setup_fields
#print axioms setup_safe
#print axioms guard_located
end SDscan.Split.HelperIdent
