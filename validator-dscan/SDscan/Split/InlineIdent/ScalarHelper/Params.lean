import SDscan.Split.InlineIdent.Scalar.PrivateWords
import SDscan.Split.InlineIdent.ScalarHelper.Slots
import SDscan.Split.InlineIdent.Scalar.At

/-! [observed] Actual parameter capture for the scalar hyphen lookahead call.
-- @ref LLP 0002.003#34-producers — distinguish descriptor homes from private temporary spill words.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarParamCode : List Instr := (sourceCode.toList.drop 27).take 7

theorem scalar_call_memory (s : Arm64.State) (offset : Addr) :
    (Arm64.exec (.branch true offset) s).mem = s.mem := rfl

theorem scalar_param_index (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarParamCode s).mem.readLE (s.x 6+0x8b0) 8 = s.x 11+1 := by
  simp [scalarParamCode,sourceCode,Lower.execList_cons,Lower.execList_nil,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execAdd,Arm64.operand,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Lower.add_value,
    scalar_call_memory,private_read_write,nowrap]

theorem scalar_param_source (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarParamCode s).mem.readLE (s.x 6+0x8e0) 8 =
      s.mem.readLE (s.x 6+0x20e8) 8 := by
  simp [scalarParamCode,sourceCode,Lower.execList_cons,Lower.execList_nil,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execAdd,Arm64.operand,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Lower.add_value,
    scalar_call_memory,private_read_write,nowrap]

theorem scalar_param_length (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarParamCode s).mem.readLE (s.x 6+0x8e8) 8 =
      s.mem.readLE (s.x 6+0x20f0) 8 := by
  simp [scalarParamCode,sourceCode,Lower.execList_cons,Lower.execList_nil,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execAdd,Arm64.operand,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Lower.add_value,
    scalar_call_memory,private_read_write,nowrap]

#print axioms scalar_param_index
#print axioms scalar_param_source
#print axioms scalar_param_length
end SDscan.Split.InlineIdent.ScalarHelper
