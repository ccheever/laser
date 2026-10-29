import SClean.Split.Rows

/-!
[inferred] Shared algebra for the fixed projection. Each proof lane can use
its own intermediate invariant while agreeing on this exact target trace.
-- @ref LLP 0002.003#34-producers — expose the zero/one-step witness without assuming semantic correctness.
-/
namespace SClean.Split
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem sourceIndex_of_pc (source : FragmentV1Machine.State) (index : Nat)
    (bound : index < 8985)
    (pc : source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    sourceIndex source = index := by
  unfold sourceIndex
  rw [pc]
  have cancel : source.entry.input.imageBase+BitVec.ofNat 64 (4*index)-source.entry.input.imageBase = BitVec.ofNat 64 (4*index) := by
    bv_omega
  rw [cancel,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  omega

theorem project_append (left right : List Arm64.Instr) (source : FragmentV1Machine.State) :
    project (left++right) source = project left source ++ project right (Word.execute left source) := by
  induction left generalizing source with
  | nil => rfl
  | cons instruction rest ih =>
    simp only [List.cons_append,project,Word.execute]
    rw [ih]
    split <;> simp

theorem project_kept (instruction : Arm64.Instr) (rest : List Arm64.Instr)
    (source : FragmentV1Machine.State) (kept : Position.kept (sourceIndex source) = true) :
    project (instruction::rest) source = Position.target (Position.point (sourceIndex source))::project rest (Word.exec instruction source) := by
  simp only [project,kept,↓reduceIte]

theorem project_deleted (instruction : Arm64.Instr) (rest : List Arm64.Instr)
    (source : FragmentV1Machine.State) (deleted : Position.kept (sourceIndex source) = false) :
    project (instruction::rest) source = project rest (Word.exec instruction source) := by
  simp only [project,deleted,Bool.false_eq_true,↓reduceIte]

/-- Every admitted caller supplies a Run; row premises do not ask the caller
for a cleaned execution or any new global invariant. -/
theorem run_of_entry (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ∃ run : Run, run.a = a ∧ run.memory = memory ∧ run.target = target := by
  obtain ⟨base,space,instructions,ir,fuel,result,observation,located,safe,scope,returned,observed,abi,
    _started,_ran,_irObserved,_irSafe,_irImmutable⟩ := ReferenceScopedPath.paired a memory target contract machine entry
  exact ⟨⟨a,memory,target,base,observation,instructions,contract,machine,entry,space,
    located,safe,scope,returned,observed,abi⟩,rfl,rfl,rfl⟩

#print axioms run_of_entry
end SClean.Split
