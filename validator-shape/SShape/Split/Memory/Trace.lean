import SShape.Split.Memory.SourceTrace
import STune.Split.Memory.PC

/-!
[inferred] Prefix facts refer to the admitted Run's actual instruction list
and its actual executed state. Source location and safety are never replaced
by a certificate's proposed path.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect the memory cursor to actual tuned execution.
-/
namespace SShape.Split.Memory.Trace
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def stateAt (run : Run) (head : List Instr) : FragmentV1Machine.State :=
  Word.execute head (Reference.state run.a run.target)

theorem entry (run : Run) (head : List Instr) : (stateAt run head).entry.input = run.a :=
  source_entry run head

theorem snoc (run : Run) (head : List Instr) (instruction : Instr) :
    stateAt run (head++[instruction]) = Word.exec instruction (stateAt run head) := by
  unfold stateAt
  rw [Word.execute_append]
  rfl

theorem index (run : Run) (head : List Instr) (index : Nat) (bound : index < 4419)
    (pc : (stateAt run head).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)) :
    SShape.sourceIndex (stateAt run head) = index := by
  apply SShape.sourceIndex_of_pc _ index bound
  rw [entry]
  exact pc

theorem instruction (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (index : Nat) (bound : index < 4419)
    (pc : (stateAt run head).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)) :
    word = Certificate.source index := by
  have located := run.located
  rw [split,Word.located_append] at located
  obtain ⟨other,inside,found,actual⟩ := located.2.1
  rw [STune.DecodeFacts.instruction_count] at inside
  change (stateAt run head).machine.pc = (stateAt run head).entry.input.imageBase+BitVec.ofNat 64 (4*other) at actual
  rw [entry run head] at actual
  have same := STune.Split.Memory.PC.unique run.a.imageBase index other (by omega) (by omega) (pc.symm.trans actual)
  subst other
  have literal := Lookup.source index bound
  rw [found,Option.getD_some] at literal
  exact literal.symm

theorem safe (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) :
    ∀ event ∈ Lower.accesses word (stateAt run head).machine, FragmentV1Machine.AccessAllowed (stateAt run head) event := by
  have safe := run.safe
  rw [split,Word.safe_append] at safe
  exact safe.2.1

theorem next_code (run : Run) (head : List Instr) (word next : Instr) (tail : List Instr)
    (split : run.instructions = head++word::next::tail) :
    ∃ index, index < 4419 ∧
      (Word.exec word (stateAt run head)).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index) := by
  have located := run.located
  rw [split,Word.located_append] at located
  obtain ⟨index,bound,found,pc⟩ := located.2.2.1
  rw [STune.DecodeFacts.instruction_count] at bound
  change (Word.exec word (stateAt run head)).machine.pc = _ at pc
  rw [Word.exec_entry] at pc
  change (Word.exec word (stateAt run head)).machine.pc =
    (stateAt run head).entry.input.imageBase+BitVec.ofNat 64 (4*index) at pc
  rw [entry run head] at pc
  exact ⟨index,bound,pc⟩

#print axioms instruction
#print axioms next_code
end SShape.Split.Memory.Trace
