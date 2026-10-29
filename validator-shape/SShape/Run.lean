import SShape.SourceIR
import SShape.Checks

/-!
[inferred] The deterministic target projection follows actual tuned PCs.
Located, safety and value facts are conclusions, never fields of the target
path. Source observations and returning safe execution come from tuned.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose a common execution witness for independent proof rows.
-/
namespace SShape
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000

def sourceIndex (source : FragmentV1Machine.State) : Nat :=
  (source.machine.pc-source.entry.input.imageBase).toNat/4

def project : List Arm64.Instr → FragmentV1Machine.State → List Arm64.Instr
  | [], _ => []
  | instruction::rest, source =>
    Certificate.emitted (sourceIndex source) ++ project rest (Word.exec instruction source)

structure Run where
  a : EntryInput
  memory : Mem
  target : FragmentV1Machine.State
  observation : Observation
  instructions : List Arm64.Instr
  contract : InputContract lexerS3 a memory
  machine : MachineEntry lexerS3 shapedImage.machine.mem shapedImage.machine.initialized shapedImage.machine.reg a memory target
  entry : ArtifactEntryFor lexerS3 shapedImage.toArtifact a target
  located : Word.Located STune.tunedImage instructions (Reference.state a target)
  safe : Word.Safe instructions (Reference.state a target)
  returned : (Word.execute instructions (Reference.state a target)).machine.pc = (Reference.state a target).entry.machine.x 30
  observed : STune.tunedImage.machine.observation a (Word.execute instructions (Reference.state a target)) = some observation
  abi : ABIFrame (Reference.state a target).entry.machine (Word.execute instructions (Reference.state a target)).machine

def Run.shaped (run : Run) : List Arm64.Instr := project run.instructions (Reference.state run.a run.target)
def Run.sourceFinal (run : Run) : FragmentV1Machine.State := Word.execute run.instructions (Reference.state run.a run.target)
def Run.targetFinal (run : Run) : FragmentV1Machine.State := Word.execute run.shaped run.target

theorem project_append (left right : List Arm64.Instr) (source : FragmentV1Machine.State) :
    project (left++right) source = project left source ++ project right (Word.execute left source) := by
  induction left generalizing source with
  | nil => rfl
  | cons instruction rest ih =>
    simp only [List.cons_append,project,Word.execute]
    rw [ih,List.append_assoc]

theorem sourceIndex_of_pc (source : FragmentV1Machine.State) (index : Nat)
    (bound : index < 4419)
    (pc : source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    sourceIndex source = index := by
  unfold sourceIndex
  rw [pc]
  have cancel : source.entry.input.imageBase+BitVec.ofNat 64 (4*index)-source.entry.input.imageBase = BitVec.ofNat 64 (4*index) := by bv_omega
  rw [cancel,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  omega

end SShape
