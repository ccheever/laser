import SShape.Split.Memory.Live
import SShape.Split.Memory.LinkMemory
import SShape.Split.Memory.SourceFront
import SClean.ReservedPath

/-! [inferred] The memory invariant retains actual control coordinates only
to interpret ADR and relocated link payloads. The observable conclusion stays
the complete byte/ghost relation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep ordinary data, saved code pointers, and actual ISA execution distinct.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure Machine (run : Run) (i : Nat) (source target : FragmentV1Machine.State) : Prop where
  sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point i)
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  bytes : Bytes.Related run.a source target
  links : Links.Related run source target
  shared : Shared i source.machine target.machine

namespace Machine

theorem initial (run : Run) : Machine run 0 (Reference.state run.a run.target) run.target := by
  have frame : run.target.machine.x 6 = run.a.frames := run.machine.2.2.2.2.2.2.2.2
  have pc := run.entry.pc
  change run.target.machine.pc = run.a.imageBase+BitVec.ofNat 64 0 at pc
  refine ⟨pc,?_,frame,frame,rfl,Bytes.initial run,Links.initial run,⟨fun _ _ => rfl,fun _ => rfl⟩⟩
  rw [MacroChecks.point_start]
  exact pc

theorem source_reserved (i : Nat) (bound : i < 4419) : ReservedInstruction (Certificate.source i) :=
  STune.Split.Memory.Machine.target_reserved i bound

theorem target_reserved (i : Nat) (bound : i < 4359) : ReservedInstruction (Certificate.target i) := by
  have inside : i < shapedImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have actual := Lookup.instruction i bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at actual
  rw [actual]
  exact shaped_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.getElem_mem inside)

theorem emitted_reserved (i : Nat) (bound : i < 4419) (word : Instr) (member : word ∈ Certificate.emitted i) :
    ReservedInstruction word := by
  obtain ⟨j,present,rfl⟩ := List.mem_map.mp member
  have all := Sound.checked i bound
  simp only [Checker.check,Bool.and_eq_true,decide_eq_true_eq] at all
  have inside := of_decide_eq_true (List.all_eq_true.mp all.1.1.1.2 j present)
  exact target_reserved j inside

theorem reserved (run : Run) (i : Nat) (bound : i < 4419) (source target : FragmentV1Machine.State)
    (pair : Machine run i source target) :
    (Word.exec (Certificate.source i) source).machine.x 6 = run.a.frames ∧
    (Word.execute (Certificate.emitted i) target).machine.x 6 = run.a.frames ∧
    (Word.exec (Certificate.source i) source).machine.sp = (Word.execute (Certificate.emitted i) target).machine.sp := by
  have left := source_reserved i bound source.machine
  have right := SClean.ReservedPath.execute (Certificate.emitted i) target (emitted_reserved i bound)
  exact ⟨left.2.1.trans pair.sourceBase,right.2.1.trans pair.targetBase,left.1.trans (pair.stack.trans right.1.symm)⟩

end Machine
end SShape.Split.Memory
