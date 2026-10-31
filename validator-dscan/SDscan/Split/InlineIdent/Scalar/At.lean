import SDscan.Split.InlineIdent.Scalar.Slots

/-! [observed] The bounded-byte helper called by the scalar hyphen test.
-- @ref LLP 0002.003#34-producers — quote only the called function, not adjacent unreachable words.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarAtCode : Array Instr := inline_code% 1 1267 15
theorem scalar_at_pin : pinned 1 1267 scalarAtCode = true := by decide +kernel
def atScalarAt (index : Nat) : Instr := scalarAtCode[index-1267]?.getD (.branch false 0)
def scalarAtBodyIndices : List Nat := [1268,1269,1270,1271,1272,1273,1274,1275,1277]
def scalarAtBody : List Instr := scalarAtBodyIndices.map atScalarAt

theorem scalar_at_body_value (s : Arm64.State) :
    (Lower.execList scalarAtBody s).x 0 =
      (s.mem (s.mem.readLE (s.x 6+0x8e0) 8+s.mem.readLE (s.x 6+0x8b0) 8)).setWidth 64 := by
  simp [scalarAtBody,scalarAtBodyIndices,atScalarAt,scalarAtCode,
    Lower.execList_cons,Lower.execList_nil,Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Arm64.shift,Arm64.extend,
    Arm64.execLogical,Arm64.Size.bytes,scalar_read_one,
    show (0 : Fin 31).val = 0 from rfl]

theorem scalar_at_body_gp (s : FragmentV1Machine.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r1 : r.val ≠ 1) (r9 : r.val ≠ 9) (r10 : r.val ≠ 10) (r12 : r.val ≠ 12) :
    (Word.execute scalarAtBody s).machine.x r = s.machine.x r := by
  have checked : scalarAtBody.all (SShape.Split.Control.stepFrame [0,1,9,10,12]) = true := by decide +kernel
  apply SShape.Split.Control.execute_frame_register [0,1,9,10,12] scalarAtBody (List.all_eq_true.mp checked) s r
  simp [r0,r1,r9,r10,r12]

theorem scalar_at_body_pc (s : Arm64.State)
    (active : s.mem.readLE (s.x 6+0x8b0) 8 < s.mem.readLE (s.x 6+0x8e8) 8) :
    (Lower.execList scalarAtBody s).pc = s.pc+40 := by
  have inactive : ¬s.mem.readLE (s.x 6+0x8e8) 8 ≤ s.mem.readLE (s.x 6+0x8b0) 8 := by
    simp only [BitVec.lt_def] at active
    simp only [BitVec.le_def]
    omega
  have inactiveNat : ¬(s.mem.readLE (s.x 6+0x8e8) 8).toNat ≤ (s.mem.readLE (s.x 6+0x8b0) 8).toNat := by
    simpa only [BitVec.le_def] using inactive
  simp [scalarAtBody,scalarAtBodyIndices,atScalarAt,scalarAtCode,
    Lower.execList_cons,Lower.execList_nil,Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.execAdd,Arm64.execLogical,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Arm64.shift,Arm64.Size.bytes,
    Arm64.condition,Lower.sub_carry,BitVec.ule_eq_decide,BitVec.le_def,inactiveNat,BitVec.add_assoc]
  split
  · rename_i impossible
    exact False.elim (inactiveNat impossible)
  · bv_omega

#print axioms scalar_at_body_value
end SDscan.Split.InlineIdent
