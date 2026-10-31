import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Loop
import SShape.Split.Control.SmallSteps

/-! [inferred] Guard, descriptor load, and constant setup at the real entry.
-- @ref LLP 0002.003#34-producers — derive loop inputs from the actual prefix instructions.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1500000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def entryIndices : List Nat := interval 1832 10
def doneIndices : List Nat := [1832,1833,1874]
def entryCode : List Arm64.Instr := targetCode.toList.take 10
def doneCode : List Arm64.Instr := doneIndices.map atTarget

theorem entry_code : entryIndices.map atTarget = entryCode := by decide +kernel
theorem entry_bounds : ∀ index ∈ entryIndices, 1832 ≤ index ∧ index < 1875 := by decide +kernel
theorem done_bounds : ∀ index ∈ doneIndices, 1832 ≤ index ∧ index < 1875 := by decide +kernel

def afterEntry (s : FragmentV1Machine.State) : FragmentV1Machine.State := Word.execute entryCode s

theorem header_flags (s : Arm64.State) :
    Arm64.condition (Arm64.execAdd s .x64 true true 31#5 11#5 (.shifted 10#5 .lsl 0)).flags 2#4 =
      decide (s.x 10 ≤ s.x 11) := by
  simp [Arm64.execAdd,Arm64.State.read,Arm64.Width.bits,Arm64.State.readX,
    Arm64.operand,Arm64.shift,Arm64.condition,Lower.sub_carry,BitVec.ule_eq_decide]

theorem entry_constants (s : FragmentV1Machine.State) : Constants (afterEntry s).machine := by
  simp [afterEntry,entryCode,targetCode,Word.execute_machine,Constants,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execMemory,Arm64.address,
    Arm64.writeback,Lower.movi_value,Arm64.State.writeV,
    show (16 : Fin 32).val = 16 from rfl,show (17 : Fin 32).val = 17 from rfl,
    show (18 : Fin 32).val = 18 from rfl,show (19 : Fin 32).val = 19 from rfl,
    show (20 : Fin 32).val = 20 from rfl,show (21 : Fin 32).val = 21 from rfl,
    show (22 : Fin 32).val = 22 from rfl]

theorem entry_source (s : FragmentV1Machine.State) :
    (afterEntry s).machine.x 1 = s.machine.mem.readLE (s.machine.x 6+0x20e8) 8 := by
  simp [afterEntry,entryCode,targetCode,Word.execute_machine,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execMemory,Arm64.address,
    Arm64.writeback,Lower.movi_value,Arm64.State.writeV,Arm64.Size.bytes,
    show (1 : Fin 31).val = 1 from rfl]

theorem entry_gp (s : FragmentV1Machine.State) (r : Fin 31) (r1 : r.val ≠ 1) :
    (afterEntry s).machine.x r = s.machine.x r := by
  have different : r ≠ 1 := by intro h; subst r; exact r1 rfl
  simp [afterEntry,entryCode,targetCode,Word.execute_machine,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execMemory,Arm64.address,
    Arm64.writeback,Lower.movi_value,Arm64.State.writeV,r1,different]

theorem entry_pc (s : FragmentV1Machine.State) (active : s.machine.x 11 < s.machine.x 10) :
    (afterEntry s).machine.pc = s.machine.pc+40 := by
  have order : ¬s.machine.x 10 ≤ s.machine.x 11 := by
    simp only [BitVec.lt_def] at active
    simp only [BitVec.le_def]
    omega
  simp [afterEntry,entryCode,targetCode,Word.execute_machine,header_flags,order,BitVec.add_assoc]

theorem done_pc (s : FragmentV1Machine.State) (inactive : s.machine.x 10 ≤ s.machine.x 11) :
    (Word.execute doneCode s).machine.pc = s.machine.pc+228 := by
  simp [doneCode,doneIndices,atTarget,targetCode,Word.execute_machine,
    header_flags,inactive,BitVec.add_assoc]

theorem entry_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10) :
    Follows atTarget base entryIndices s.machine := by
  have order : ¬s.machine.x 10 ≤ s.machine.x 11 := by
    simp only [BitVec.lt_def] at active
    simp only [BitVec.le_def]
    omega
  simp [entryIndices,interval,SShape.Split.Control.machineFollows,atTarget,targetCode,
    header_flags,order,pc,BitVec.add_assoc]

theorem done_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (inactive : s.machine.x 10 ≤ s.machine.x 11) :
    Follows atTarget base doneIndices s.machine := by
  simp [doneIndices,SShape.Split.Control.machineFollows,atTarget,targetCode,
    header_flags,inactive,pc,BitVec.add_assoc]

theorem entry_safe (s : FragmentV1Machine.State)
    (home : AccessAllowed s ⟨true,s.machine.x 6+0x20e8,8⟩) : Word.Safe entryCode s := by
  let first : List Arm64.Instr := entryCode.take 2
  let load : Arm64.Instr := .memory true .x 1 6 (.offset 0x20e8)
  have split : entryCode = first++load::setupCode := by decide +kernel
  have firstSafe : Word.Safe first s := free_safe first s (by decide +kernel)
  rw [split,Word.safe_append]
  refine ⟨firstSafe,?_,free_safe setupCode _ (by decide +kernel)⟩
  intro event member
  simp only [load,Lower.accesses,List.mem_singleton] at member
  subst event
  have permission := read_after s first _ 8 home
  simpa [first,entryCode,targetCode,Word.execute,Word.exec,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.writeX,Arm64.operand,Arm64.shift,Arm64.State.readX,
    Arm64.address,Arm64.Size.bytes] using permission

theorem done_safe (s : FragmentV1Machine.State) : Word.Safe doneCode s :=
  free_safe doneCode s (by decide +kernel)

theorem done_gp (s : FragmentV1Machine.State) (r : Fin 31) :
    (Word.execute doneCode s).machine.x r = s.machine.x r := by
  simp [doneCode,doneIndices,atTarget,targetCode,Word.execute_machine,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX]

#print axioms entry_safe
#print axioms entry_follows
end SDscan.Split.InlineIdent.Helper
