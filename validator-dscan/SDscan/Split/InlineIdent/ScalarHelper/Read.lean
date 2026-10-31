import SDscan.Split.InlineIdent.ScalarHelper.Code
import SDscan.Split.InlineIdent.ScalarHelper.Header

/-! [inferred] The predecessor classifies the actual byte at its local cursor.
-- @ref LLP 0002.003#34-producers — combine only small scalar state equations.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def atScalar (index : Nat) : Arm64.Instr := sourceCode[index-1832]?.getD (.branch false 0)
def scalarReadCode : List Arm64.Instr := scalarLoadCode++scalarClassifyCode
def scalarReadIndices : List Nat := interval 1832 18

theorem scalar_read_pin : scalarReadIndices.map atScalar = scalarReadCode := by decide +kernel

def scalarCurrent (s : FragmentV1Machine.State) : Byte :=
  s.machine.mem (s.machine.mem.readLE (s.machine.x 6+0x20e8) 8+s.machine.x 11)

theorem scalar_read_value (s : FragmentV1Machine.State) :
    (Word.execute scalarReadCode s).machine.x 0 =
      if SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) then 0 else 1 := by
  rw [scalarReadCode,Word.execute_append]
  change (Lower.execList scalarClassifyCode (Word.execute scalarLoadCode s).machine).x 0 = _
  rw [scalar_classify_value]
  have loaded := scalar_load_byte s.machine
  change (Word.execute scalarLoadCode s).machine.x 12 = (scalarCurrent s).setWidth 64 at loaded
  rw [loaded]

theorem scalar_read_byte (s : FragmentV1Machine.State) :
    (Word.execute scalarReadCode s).machine.x 12 = (scalarCurrent s).setWidth 64 := by
  rw [scalarReadCode,Word.execute_append,scalar_classify_frame _ 12 (by decide) (by decide) (by decide)]
  exact scalar_load_byte s.machine

theorem scalar_read_gp (s : FragmentV1Machine.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r1 : r.val ≠ 1) (r4 : r.val ≠ 12) (r17 : r.val ≠ 17) :
    (Word.execute scalarReadCode s).machine.x r = s.machine.x r := by
  rw [scalarReadCode,Word.execute_append,scalar_classify_frame _ r r0 r1 r17]
  exact scalar_load_gp s.machine r r1 r4

theorem scalar_read_pc (s : FragmentV1Machine.State) (active : s.machine.x 11 < s.machine.x 10) :
    (Word.execute scalarReadCode s).machine.pc = s.machine.pc+72 := by
  have linear : Recipe.linear scalarClassifyCode = true := by decide +kernel
  have length : scalarClassifyCode.length = 13 := by decide +kernel
  rw [scalarReadCode,Word.execute_append,Word.execute_machine,Recipe.linear_pc _ _ linear,length]
  have first := scalar_load_pc s.machine active
  change (Word.execute scalarLoadCode s).machine.pc = s.machine.pc+20 at first
  rw [first]
  bv_omega

#print axioms scalar_read_value
end SDscan.Split.InlineIdent.ScalarHelper
