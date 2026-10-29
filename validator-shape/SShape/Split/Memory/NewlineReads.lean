import SShape.Split.Memory.NewlineSound
import SShape.Split.Memory.MemoryRules

/-! [inferred] The descriptor word is an ordinary fixed private slot. The
guarded byte read inherits its actual tuned-source footprint; equal retained
bytes justify the target's branch condition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect the shortened newline loads to actual byte origins.
-/
namespace SShape.Split.Memory.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroData
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def beforeByte : List Instr := [MacroData.code data 76,MacroData.code data 77,MacroData.code data 78,MacroData.code data 79,MacroData.code data 80]
def byteInstruction : Instr := MacroData.code data 81

theorem byte_shape : byteInstruction = .memory true .b 3 1 (.reg 13 .uxtx 0) := by decide +kernel

theorem split_at_byte (k : Nat) (bound : k < 3) (nonzero : k ≠ 0) :
    old k = beforeByte++byteInstruction::(old k).drop 6 := by
  match k with
  | 0 => exact False.elim (nonzero rfl)
  | 1 => decide +kernel
  | 2 => decide +kernel
  | rest+3 => omega

theorem before_byte_address (source : FragmentV1Machine.State) :
    (Arm64.address (Word.execute beforeByte source).machine 1 (.reg 13 .uxtx 0)).1 = byteAddress source.machine := by
  simp [beforeByte,byteAddress,pointer,data,MacroData.code,Word.execute,Word.exec,
    Lower.exec_add,Lower.Utf8Layer.exec_select_any,Lower.exec_branchCond,Lower.exec_memory,
    Arm64.execAdd,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.State.write,
    Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,Arm64.operand,
    Arm64.shift,Arm64.Size.bytes,show (13 : Fin 31).val = 13 from rfl,show (6 : Fin 31).val = 6 from rfl]

theorem source_byte_domain (run : Run) (head tail : List Instr) (k : Nat) (bound : k < 3)
    (nonzero : k ≠ 0) (split : run.instructions = head++old k++tail) :
    Bytes.Domain run.a (byteAddress (Trace.stateAt run head).machine) := by
  have pieces := split_at_byte k bound nonzero
  have actualSplit : run.instructions = (head++beforeByte)++byteInstruction::((old k).drop 6++tail) := by
    have actual := split
    rw [pieces] at actual
    simpa only [List.append_assoc,List.cons_append] using actual
  obtain ⟨front⟩ := source_front run (head++beforeByte) byteInstruction ((old k).drop 6++tail) actualSplit
  have domain := SourceFront.ordinary run (head++beforeByte) byteInstruction front true .b 3 1 (.reg 13 .uxtx 0) byte_shape (by decide)
  have first := domain 0 (by change 0 < 1; decide)
  have actual : Trace.stateAt run (head++beforeByte) = Word.execute beforeByte (Trace.stateAt run head) := by
    unfold Trace.stateAt
    rw [Word.execute_append]
  rw [actual,before_byte_address,BitVec.add_zero] at first
  exact first

theorem equal_byte (run : Run) (source target : FragmentV1Machine.State) (pair : Machine run 76 source target)
    (domain : Bytes.Domain run.a (byteAddress source.machine)) : byte source.machine = byte target.machine := by
  let slot : Fin 3238 := ⟨2452,by decide⟩
  have separate : 8*slot.val ∉ SClean.Links.proposal.links := by decide +kernel
  have retained := Bytes.direct_range run slot separate
  have pointerEq : pointer source.machine = pointer target.machine := by
    unfold pointer
    rw [pair.sourceBase,pair.targetBase]
    apply Lower.readLE_congr
    intro i bound
    exact (pair.bytes _ (retained i bound)).1
  have cursor := pair.shared.1 13 (by decide +kernel)
  have address : byteAddress source.machine = byteAddress target.machine := by
    simp only [byteAddress,pointerEq,cursor]
  have equal := STune.Split.Memory.actual_read (Bytes.Domain run.a) source target pair.bytes
    (byteAddress source.machine) (byteAddress target.machine) 1 address (by
      intro i bound
      have same : i = 0 := by omega
      subst i
      simpa only [BitVec.add_zero] using domain)
  exact congrArg (BitVec.setWidth 64) equal

theorem condition_transfer (run : Run) (source target : FragmentV1Machine.State) (pair : Machine run 76 source target)
    (k : Nat) (bound : k < 3) (condition : Condition k source.machine)
    (domain : guard source.machine = true → Bytes.Domain run.a (byteAddress source.machine)) :
    Condition k target.machine := by
  have cursor := pair.shared.1 13 (by decide +kernel)
  have length := pair.shared.1 9 (by decide +kernel)
  have guards : guard source.machine = guard target.machine := by simp only [guard,cursor,length]
  match k with
  | 0 =>
    change guard target.machine = false
    rw [←guards]
    exact condition
  | 1 =>
    have equal := equal_byte run source target pair (domain condition.1)
    change guard target.machine = true ∧ byte target.machine = 10
    rw [←guards,←equal]
    exact condition
  | 2 =>
    have equal := equal_byte run source target pair (domain condition.1)
    change guard target.machine = true ∧ byte target.machine ≠ 10
    rw [←guards,←equal]
    exact condition
  | rest+3 => omega

end SShape.Split.Memory.Newline
