import SDscan.Split.InlineIdent.Scalar.Predicates
import SShape.Split.Control.MacroFrame

/-! [inferred] The scalar predecessor's header uses the same cursor and source.
-- @ref LLP 0002.003#34-producers — expose the actual loaded byte before comparing scan results.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarLoadCode : List Instr := sourceCode.toList.take 4
def scalarClassifyCode : List Instr := (sourceCode.toList.drop 4).take 13

theorem scalar_classify_parts : scalarClassifyCode = scalarWordCode ++
    [.moveWide .x64 .movz 1 1 0,.logical .x64 .eor false 0 0 (.shifted 1 .lsl 0)] := by decide +kernel

theorem scalar_invert_word (s : Arm64.State) :
    (Lower.execList [.moveWide .x64 .movz 1 1 0,
      .logical .x64 .eor false 0 0 (.shifted 1 .lsl 0)] s).x 0 = s.x 0 ^^^ 1 := by
  rfl

theorem scalar_classify_value (s : Arm64.State) :
    (Lower.execList scalarClassifyCode s).x 0 =
      if SShape.Split.Values.wordPredicate (s.x 4) then 0 else 1 := by
  rw [scalar_classify_parts,Lower.execList_append]
  have word := scalar_word_value s
  rw [scalar_invert_word]
  rw [word]
  cases SShape.Split.Values.wordPredicate (s.x 4) <;> rfl

theorem scalar_read_one (memory : Mem) (address : Addr) :
    (memory.readLE address 1).setWidth 64 = (memory address).setWidth 64 := by
  apply congrArg (BitVec.setWidth 64)
  apply BitVec.eq_of_toNat_eq
  change ((0#0 ++ memory address) : BitVec 8).toNat = (memory address).toNat
  simp only [BitVec.toNat_append,BitVec.toNat_ofNat,Nat.zero_mod,Nat.zero_shiftLeft,Nat.zero_or]

theorem scalar_load_byte (s : Arm64.State) :
    (Lower.execList scalarLoadCode s).x 4 =
      (s.mem ((s.mem.readLE (s.x 6+0x47c8) 8)+s.x 5)).setWidth 64 := by
  simp [scalarLoadCode,sourceCode,Lower.execList_cons,Lower.execList_nil,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.operand,Arm64.shift,Arm64.extend,Arm64.Size.bytes,scalar_read_one,
    show (4 : Fin 31).val = 4 from rfl]

theorem scalar_load_gp (s : Arm64.State) (r : Fin 31) (r1 : r.val ≠ 1) (r4 : r.val ≠ 4) :
    (Lower.execList scalarLoadCode s).x r = s.x r := by
  have rOne : r ≠ 1 := by intro same; subst r; exact r1 rfl
  have rFour : r ≠ 4 := by intro same; subst r; exact r4 rfl
  simp [scalarLoadCode,sourceCode,Lower.execList_cons,Lower.execList_nil,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execMemory,Arm64.address,Arm64.writeback,
    r1,r4,rOne,rFour]

theorem scalar_load_pc (s : Arm64.State) (active : s.x 5 < s.x 7) :
    (Lower.execList scalarLoadCode s).pc = s.pc+16 := by
  have inactive : ¬s.x 7 ≤ s.x 5 := by
    simp only [BitVec.lt_def] at active
    simp only [BitVec.le_def]
    omega
  simp [scalarLoadCode,sourceCode,Lower.execList_cons,Lower.execList_nil,
    header_flags,inactive,Arm64.execMemory,Arm64.address,Arm64.writeback,BitVec.add_assoc]

theorem scalar_classify_frame (s : FragmentV1Machine.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r1 : r.val ≠ 1) (r17 : r.val ≠ 17) :
    (Word.execute scalarClassifyCode s).machine.x r = s.machine.x r := by
  have checked : scalarClassifyCode.all (SShape.Split.Control.stepFrame [0,1,17]) = true := by decide +kernel
  apply SShape.Split.Control.execute_frame_register [0,1,17] scalarClassifyCode (List.all_eq_true.mp checked) s r
  simp [r0,r1,r17]

#print axioms scalar_classify_value
#print axioms scalar_load_byte
end SDscan.Split.InlineIdent
