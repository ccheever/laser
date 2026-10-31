import SDscan.Split.InlineIdent.Scalar.At
import SDscan.Split.InlineIdent.Scalar.PrivateWords
import SDscan.Split.InlineIdent.Scalar.RegisterFrame

/-! [inferred] The scalar byte helper stores its byte and restores its caller.
-- @ref LLP 0002.003#34-producers — model the private result and saved LR separately.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarAtReturn : List Instr := [1278,1279,1280,1281].map atScalarAt

theorem scalar_return_memory (s : Arm64.State) (r : Reg) (returned : Bool) :
    (Arm64.exec (.branchReg r returned) s).mem = s.mem := rfl

theorem scalar_return_pc (s : Arm64.State) (r : Reg) (returned : Bool) :
    (Arm64.exec (.branchReg r returned) s).pc = s.readX r := rfl

theorem scalar_at_return_result (s : Arm64.State) :
    (Lower.execList scalarAtReturn s).mem.readLE (s.x 6+0x8f0) 8 = s.x 10 := by
  simp [scalarAtReturn,atScalarAt,scalarAtCode,Lower.execList_cons,Lower.execList_nil,
    scalar_return_memory,Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.readX,Arm64.State.writeX,readLE_writeLE]

theorem scalar_at_return_pc (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList scalarAtReturn s).pc = s.mem.readLE (s.x 6+0xaf8) 8 := by
  simp [scalarAtReturn,atScalarAt,scalarAtCode,Lower.execList_cons,Lower.execList_nil,
    scalar_return_pc,Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.readX,Arm64.State.writeX,private_read_write,nowrap]

theorem scalar_at_return_gp (s : Arm64.State) (r : Fin 31) (different : r.val ≠ 30) :
    (Lower.execList scalarAtReturn s).x r = s.x r := by
  have checked : scalarAtReturn.all (scalarFrameCheck [30]) = true := by decide +kernel
  exact scalar_frame_list [30] scalarAtReturn (List.all_eq_true.mp checked) s r (by simp [different])

#print axioms scalar_at_return_result
#print axioms scalar_at_return_pc
end SDscan.Split.InlineIdent
