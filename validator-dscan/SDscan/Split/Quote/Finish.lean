import SDscan.Split.Quote.CommonRegions
import SDscan.Split.Quote.LiveWrites
import SDscan.Split.Quote.Source

/-! [inferred] A paired complete path transports the actual initialized
observation and full ABI, and then supplies every frozen completion clause
with one fuel and final state.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the completion interface from an actual paired path.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem observe_pair (run : Run 2) (s t : FragmentV1Machine.State) (mask : Nat)
    (registers : RegisterAgree mask s.machine t.machine)
    (memory : CommonMemory run.a s.machine.mem t.machine.mem) (ghosts : s.initialized = t.initialized)
    (observed : (before 2).machine.observation run.a s = some run.observation) :
    (after 2).machine.observation run.a t = some run.observation := by
  change observeChecked run.a t.machine.mem t.initialized (t.machine.x 0).toNat (t.machine.x 1).toNat
    (t.machine.x 2).toNat = some run.observation
  rw [←registers.registers.1 0 (Or.inl (by decide)),←registers.registers.1 1 (Or.inl (by decide)),
    ←registers.registers.1 2 (Or.inl (by decide))]
  apply SPromote.Observation.checked run.a s t _ _ _ _ _ run.observation observed
  · intro i bound
    let region : Region := ⟨lexerS3.entry.tokens,.tokens,run.a.tokens,run.a.tokenCapacity*16,4,true⟩
    have member : region ∈ entryRegions lexerS3 run.a := by simp [region,entryRegions]
    have nowrap := (run.contract.2.2.2.2.2.2.1 region member).1
    have inside := Hoare.CoreRules.region_offset_contains region nowrap i (by simpa only [region,Nat.mul_comm] using bound)
    exact ⟨memory _ (region_common run region member (by change BufferRole.tokens ≠ .constant; decide) _ inside),congrFun ghosts _⟩
  · intro i bound
    let region : Region := ⟨lexerS3.entry.refusals,.refusals,run.a.refusals,240,4,true⟩
    have member : region ∈ entryRegions lexerS3 run.a := by simp [region,entryRegions]
    have nowrap := (run.contract.2.2.2.2.2.2.1 region member).1
    have inside := Hoare.CoreRules.region_offset_contains region nowrap i bound
    exact ⟨memory _ (region_common run region member (by change BufferRole.refusals ≠ .constant; decide) _ inside),congrFun ghosts _⟩

theorem abi_pair (run : Run 2) (s t : Arm64.State) (mask : Nat)
    (same : RegisterAgree mask s t) (abi : ABIFrame (sourceInitial run).entry.machine s) :
    ABIFrame run.target.entry.machine t := by
  have stack : (sourceInitial run).entry.machine.sp = run.target.entry.machine.sp := by rw [run.entry.canonical]; rfl
  have gp : (sourceInitial run).entry.machine.x = run.target.entry.machine.x := by rw [run.entry.canonical]; rfl
  have vectors : (sourceInitial run).entry.machine.v = run.target.entry.machine.v := by rw [run.entry.canonical]; rfl
  refine ⟨same.stack.symm.trans (abi.1.trans stack),?_,?_,?_,?_⟩
  · exact (same.registers.1 30 (Or.inl (by decide))).symm.trans (abi.2.1.trans (congrFun gp 30))
  · exact (same.registers.1 18 (Or.inl (by decide))).symm.trans (abi.2.2.1.trans (congrFun gp 18))
  · intro r lo hi
    exact (same.registers.1 r (Or.inl (by omega))).symm.trans ((abi.2.2.2.1 r lo hi).trans (congrFun gp r))
  · intro r lo hi
    exact (same.registers.2 r (Or.inl (by omega))).symm.trans ((abi.2.2.2.2 r lo hi).trans (congrFun vectors r))

theorem completion_of_pair (run : Run 2) (path : SourcePath run) (code : List Arm64.Instr)
    (decoded : Word.Decodes code run.target) (safe : Word.Safe code run.target)
    (inCode : Word.InCode (after 2).toArtifact code run.target)
    (reserved : ∀ instruction ∈ code, ReservedInstruction instruction)
    (same : RegisterAgree 0 (Word.execute path.instructions (sourceInitial run)).machine (Word.execute code run.target).machine)
    (memory : CommonMemory run.a (Word.execute path.instructions (sourceInitial run)).machine.mem (Word.execute code run.target).machine.mem)
    (ghosts : (Word.execute path.instructions (sourceInitial run)).initialized = (Word.execute code run.target).initialized) :
    MachineCompletion (after 2) run.a run.target run.observation := by
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 (after 2) run.a run.target
    (SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine) run.entry
  have input : run.target.entry.input = run.a := by rw [run.entry.canonical]; rfl
  have returned : (Word.execute code run.target).machine.pc = run.target.entry.machine.x 30 := by
    rw [←same.pc,path.returned,run.entry.canonical]
    rfl
  have host : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
  have aligned : (run.target.entry.machine.x 30).toNat%4 = 0 := by rw [host]; exact run.entry.returnAligned
  have outside : ¬ InsideImage (after 2).words run.target.entry.input.imageBase (run.target.entry.machine.x 30) := by
    rw [input,host]
    exact run.entry.returnOutside
  exact Word.completion_of_path (after 2) run.a run.target code run.observation decoded safe inCode reserved
    runtime.compatible input returned aligned outside
    (observe_pair run _ _ 0 same memory ghosts path.observed) (abi_pair run _ _ 0 same path.abi)

#print axioms completion_of_pair
end SDscan.Split.Quote
