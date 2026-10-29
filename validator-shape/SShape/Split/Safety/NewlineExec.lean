import SShape.Split.Safety.NewlineData

-- @ref LLP 0002.003#34-producers — interpret the literal guarded-loop prefixes on arbitrary machine states.
namespace SShape.Split.Safety.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

@[simp] theorem exec_descriptor (s : Arm64.State) :
    exec descriptorLoad s = {s.writeX (1#5) (descriptor s) with pc := s.pc+4} := by
  rw [descriptorLoad, STune.Split.Safety.memory_load s .x (1#5) (6#5) (.offset 19616#64) (by decide) (by rfl)]
  simp [descriptor,address,State.readX,Size.bytes]

@[simp] theorem exec_old_byte (s : Arm64.State) :
    exec oldByteLoad s = {s.writeX (3#5) ((s.mem.readLE (s.x 1+s.x 13) 1).setWidth 64) with pc := s.pc+4} := by
  rw [oldByteLoad, STune.Split.Safety.memory_load s .b (3#5) (1#5) (.reg (13#5) .uxtx 0) (by decide) (by rfl)]
  simp [address,State.readX,Size.bytes,extend]

@[simp] theorem exec_new_byte (s : Arm64.State) :
    exec newByteLoad s = {s.writeX (0#5) ((s.mem.readLE (s.x 1+s.x 13) 1).setWidth 64) with pc := s.pc+4} := by
  rw [newByteLoad, STune.Split.Safety.memory_load s .b (0#5) (1#5) (.reg (13#5) .uxtx 0) (by decide) (by rfl)]
  simp [address,State.readX,Size.bytes,extend]

attribute [local simp] descriptorLoad oldByteLoad newByteLoad

theorem old_guard_positions (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat) :
    AtSteps base sourceExit s := by
  have guardRev : ¬ (s.machine.x 13).toNat < (s.machine.x 9).toNat := by omega
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,AtSteps,AtMachine,BitVec.ule_eq_decide,guard,guardRev,pc]
  all_goals bv_omega

theorem old_equal_positions (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) :
    AtSteps base (sourceFull.take 12) s := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,AtSteps,AtMachine,BitVec.ule_eq_decide,guard,guardRev,pc]
  all_goals bv_omega

theorem old_continue_positions (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) (letter : byte s.machine ≠ 10#64) :
    AtSteps base (sourceFull.take 15) s := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  have letterNat : ¬ (byte s.machine).toNat = 10 := by intro equal; exact letter (BitVec.eq_of_toNat_eq equal)
  simp only [byte,descriptor] at letter letterNat
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,AtSteps,AtMachine,BitVec.ule_eq_decide,guard,guardRev,pc,letter,letterNat]
  all_goals bv_omega

theorem old_guard_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat) :
    (Word.execute oldExit s).machine.pc = base+BitVec.ofNat 64 (4*91) := by
  have guardRev : ¬ (s.machine.x 13).toNat < (s.machine.x 9).toNat := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,pc]
  all_goals bv_omega

theorem old_equal_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) (letter : byte s.machine = 10#64) :
    (Word.execute oldEqual s).machine.pc = base+BitVec.ofNat 64 (4*91) := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  have letterNat : (byte s.machine).toNat = 10 := by exact congrArg BitVec.toNat letter
  simp only [byte,descriptor] at letter letterNat
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,pc,letter,letterNat]
  all_goals bv_omega

theorem old_continue_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) (letter : byte s.machine ≠ 10#64) :
    (Word.execute oldContinue s).machine.pc = base+BitVec.ofNat 64 (4*76) := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  have letterNat : ¬ (byte s.machine).toNat = 10 := by intro equal; exact letter (BitVec.eq_of_toNat_eq equal)
  simp only [byte,descriptor] at letter letterNat
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,pc,letter,letterNat]
  all_goals bv_omega

theorem new_guard_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat) :
    (Word.execute newGuard s).machine.pc = base+BitVec.ofNat 64 (4*84) := by
  have guardRev : ¬ (s.machine.x 13).toNat < (s.machine.x 9).toNat := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,pc]
  all_goals bv_omega

theorem new_equal_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) (letter : byte s.machine = 10#64) :
    (Word.execute newEqual s).machine.pc = base+BitVec.ofNat 64 (4*84) := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  have letterNat : (byte s.machine).toNat = 10 := by exact congrArg BitVec.toNat letter
  simp only [byte,descriptor] at letter letterNat
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,pc,letter,letterNat]
  all_goals bv_omega

theorem new_continue_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*76)) (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) (letter : byte s.machine ≠ 10#64) :
    (Word.execute targetFull s).machine.pc = base+BitVec.ofNat 64 (4*76) := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  have letterNat : ¬ (byte s.machine).toNat = 10 := by intro equal; exact letter (BitVec.eq_of_toNat_eq equal)
  simp only [byte,descriptor] at letter letterNat
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,pc,letter,letterNat]
  all_goals bv_omega

theorem old_continue_cursor (s : FragmentV1Machine.State)
     (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) (letter : byte s.machine ≠ 10#64) :
    (Word.execute oldContinue s).machine.x 13 = s.machine.x 13+1 := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  have letterNat : ¬ (byte s.machine).toNat = 10 := by intro equal; exact letter (BitVec.eq_of_toNat_eq equal)
  simp only [byte,descriptor] at letter letterNat
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,letter,letterNat]
  all_goals bv_omega

theorem new_continue_cursor (s : FragmentV1Machine.State)
     (guard : (s.machine.x 13).toNat < (s.machine.x 9).toNat) (letter : byte s.machine ≠ 10#64) :
    (Word.execute targetFull s).machine.x 13 = s.machine.x 13+1 := by
  have guardRev : ¬ (s.machine.x 9).toNat ≤ (s.machine.x 13).toNat := by omega
  have letterNat : ¬ (byte s.machine).toNat = 10 := by intro equal; exact letter (BitVec.eq_of_toNat_eq equal)
  simp only [byte,descriptor] at letter letterNat
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := decide) [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl,BitVec.ule_eq_decide,guard,guardRev,letter,letterNat]
  all_goals bv_omega

theorem old_descriptor_address (s : FragmentV1Machine.State) :
    (address (Word.execute oldGuard s).machine (6#5) (.offset 19616#64)).1 = s.machine.x 6+19616#64 := by
  rw [Word.execute_machine]
  simp [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl]

theorem old_byte_address (s : FragmentV1Machine.State) :
    (address (Word.execute oldBeforeByte s).machine (1#5) (.reg (13#5) .uxtx 0)).1 = descriptor s.machine+s.machine.x 13 := by
  rw [Word.execute_machine]
  simp [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl]

theorem new_descriptor_address (s : FragmentV1Machine.State) :
    (address (Word.execute newGuard s).machine (6#5) (.offset 19616#64)).1 = s.machine.x 6+19616#64 := by
  rw [Word.execute_machine]
  simp [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl]

theorem new_byte_address (s : FragmentV1Machine.State) :
    (address (Word.execute newBeforeByte s).machine (1#5) (.reg (13#5) .uxtx 0)).1 = descriptor s.machine+s.machine.x 13 := by
  rw [Word.execute_machine]
  simp [sourceFull,sourceExit,targetFull,oldExit,oldGuard,oldBeforeByte,oldEqual,oldContinue,newGuard,newBeforeByte,newEqual,stepCode,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,Lower.add_value,execMemory,writeback,address,Size.bytes,extend,descriptor,byte,show (1 : Fin 31).val = 1 from rfl,show (3 : Fin 31).val = 3 from rfl,show (6 : Fin 31).val = 6 from rfl,show (9 : Fin 31).val = 9 from rfl,show (13 : Fin 31).val = 13 from rfl,Lower.execList,List.foldl]

end SShape.Split.Safety.Newline
