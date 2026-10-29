import SClean.Split.Memory.StoreShape

/-!
[inferred] A memory-only induction over the frozen projection. Its remaining
operand premise is about actual registers at stores, with no memory equality
or fresh-load-name assumption hidden in that premise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve raw output bytes and initialization at every prefix.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def optionalExec (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) :=
  match instruction with
  | none => target
  | some instruction => Word.exec instruction target

structure StoreOperands (a : EntryInput) (instruction : Arm64.Instr)
    (source target : FragmentV1Machine.State) : Prop where
  sourceBase : source.machine.x 6 = a.frames
  targetBase : target.machine.x 6 = a.frames
  common : ∀ (size : Arm64.Size) (input base : Fin 31) (offset : Addr),
    instruction = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset) →
    base.val ≠ 6 →
    source.machine.x base = target.machine.x base ∧
      source.machine.x input = target.machine.x input

theorem step_memory (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory)
    (instruction : Arm64.Instr) (candidate : Option Arm64.Instr)
    (source target : FragmentV1Machine.State)
    (shape : StoreForm instruction candidate)
    (operands : StoreOperands a instruction source target)
    (related : EqualOn (Visible a) source target) :
    EqualOn (Visible a) (Word.exec instruction source) (optionalExec candidate target) := by
  cases shape with
  | silent left right =>
    apply SPromote.MemoryFrame.pair_frame (Visible a) source target _ _ related
    · exact SPromote.MemoryFrame.no_stores (Visible a) instruction source
        (noStores_sound instruction left source.machine)
    · cases candidate with
      | none => intro address member; exact ⟨rfl,rfl⟩
      | some next =>
        exact SPromote.MemoryFrame.no_stores (Visible a) next target
          (noStores_sound next (right next (by simp)) target.machine)
  | frame input slot left right =>
    rw [right]
    change EqualOn (Visible a) (Word.exec instruction source) (Word.exec instruction target)
    rw [left]
    have nowrap := (contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem lexerS3 a)).1
    exact SPromote.MemoryFrame.pair_frame (Visible a) source target _ _ related
      (private_frame a memory contract source (.store input slot) operands.sourceBase nowrap)
      (private_frame a memory contract target (.store input slot) operands.targetBase nowrap)
  | ordinary size input base offset scalar nonframe nonlink left right =>
    have same := operands.common size input base offset left nonframe
    rw [right]
    change EqualOn (Visible a) (Word.exec instruction source) (Word.exec instruction target)
    rw [left]
    exact common_store a source target size input base offset scalar same.1 same.2 related

def OperandPath (a : EntryInput) : List Arm64.Instr →
    FragmentV1Machine.State → FragmentV1Machine.State → Prop
  | [],_,_ => True
  | instruction::rest,source,target =>
    StoreOperands a instruction source target ∧
      OperandPath a rest (Word.exec instruction source)
        (optionalExec (projectedAt (sourceIndex source)) target)

theorem project_cons_execute (instruction : Arm64.Instr) (rest : List Arm64.Instr)
    (source target : FragmentV1Machine.State) :
    Word.execute (project (instruction::rest) source) target =
      Word.execute (project rest (Word.exec instruction source))
        (optionalExec (projectedAt (sourceIndex source)) target) := by
  by_cases kept : Position.kept (sourceIndex source) = true
  all_goals simp only [project,projectedAt,kept,Bool.false_eq_true,↓reduceIte,Word.execute,optionalExec]

theorem trace_memory (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory)
    (schedule : ∀ index, index < 8985 →
      StoreForm (Position.source index) (projectedAt index))
    (instructions : List Arm64.Instr) (source target : FragmentV1Machine.State)
    (located : Word.Located SPromote.promotedImage instructions source)
    (operands : OperandPath a instructions source target)
    (related : EqualOn (Visible a) source target) :
    EqualOn (Visible a) (Word.execute instructions source)
      (Word.execute (project instructions source) target) := by
  induction instructions generalizing source target with
  | nil => exact related
  | cons instruction rest ih =>
    have position := located_source source instruction located.1
    have shape : StoreForm instruction (projectedAt (sourceIndex source)) := by
      rw [position.2]
      exact schedule (sourceIndex source) position.1
    have next := step_memory a memory contract instruction _ source target shape operands.1 related
    rw [project_cons_execute]
    exact ih _ _ located.2 operands.2 next

theorem output_of_operands (run : Run)
    (schedule : ∀ index, index < 8985 →
      StoreForm (Position.source index) (projectedAt index))
    (operands : OperandPath run.a run.instructions
      (ReferenceEntry.state run.a run.base run.target) run.target) :
    OutputMemory run.a run.sourceFinal run.targetFinal := by
  apply output_of_visible run.a run.memory run.contract
  exact trace_memory run.a run.memory run.contract schedule run.instructions _ _
    run.located operands (initial run)

#print axioms trace_memory
#print axioms output_of_operands
end SClean.Split.Memory
