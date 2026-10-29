import SClean.Split.Values.Invariant
import SClean.ReservedRows
import SClean.ClassifiedOrigins

/-!
[inferred] The machine component retains common public memory and relocated
pool bytes, separately interpreted saved links, and actual mapped PCs. It
makes no claim that dead private payloads agree.
-- @ref LLP 0002.003#34-producers — state the concrete machine invariant used only by the values proof.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def optionalExec (next : Option Arm64.Instr) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match next with | none => target | some instruction => Word.exec instruction target

@[simp] theorem optional_machine (next : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    (optionalExec next target).machine = JointInterpretation.optional next target.machine := by
  cases next <;> rfl

structure MachinePair (run : Run) (context index : Nat) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (ReferenceEntry.state run.a run.base run.target).entry
  targetEntry : target.entry = run.target.entry
  sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point index)
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  memory : MachineMemory.EqualOn (MachineMemory.Visible run.a) source target
  pool : ∀ i, i < 309 → source.machine.mem (sourcePool run.base+BitVec.ofNat 64 i) =
    target.machine.mem (targetPool run.a+BitVec.ofNat 64 i)
  reachable : (Links.atRow context index).reachable = true
  sourceOrigins : LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30))
    run.a.frames (Links.atRow context index) source.machine
  targetOrigins : LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30))
    run.a.frames (Links.atRow context index) target.machine

theorem machine_initial (run : Run) :
    MachinePair run 0 0 (ReferenceEntry.state run.a run.base run.target) run.target := by
  have initial := Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space
  exact ⟨rfl,rfl,initial.sourcePC,initial.targetPC,initial.sourceBase,initial.targetBase,initial.stack,
    initial.memory,fun i bound => (initial.pool i bound).1,initial.linkReachable,initial.sourceOrigins,initial.targetOrigins⟩

theorem MachinePair.sourceRegions {run : Run} {context index : Nat} {source target : FragmentV1Machine.State}
    (pair : MachinePair run context index source target) :
    source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base) := by rw [pair.sourceEntry]; rfl

theorem MachinePair.targetRegions {run : Run} {context index : Nat} {source target : FragmentV1Machine.State}
    (pair : MachinePair run context index source target) : target.entry.regions = entryRegions lexerS3 run.a := by
  rw [pair.targetEntry,run.entry.canonical]
  rfl

theorem source_pool_nowrap (run : Run) : (sourcePool run.base).toNat+309 ≤ 2^64 :=
  (Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space).sourcePoolNoWrap

theorem target_pool_nowrap (run : Run) : (targetPool run.a).toNat+309 ≤ 2^64 :=
  (Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space).targetPoolNoWrap

#print axioms machine_initial
end SClean.Split.Values
