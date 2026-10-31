import SDscan.Split.InlineIdent.Scalar.Offsets
namespace SDscan.Split.InlineIdent
open Validator
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

def scalarAdvanceLiteral : List Arm64.Instr := [
  .addSub .x64 false false 0 5 (.imm 1),
  .logical .x64 .orr false 5 31 (.shifted 0 .lsl 0),
  .branch false 18446744073709551276#64]

theorem scalar_advance_projection (s : Arm64.State) :
    (Lower.execList scalarAdvanceLiteral s).pc = s.pc+4+4+18446744073709551276#64 := by rfl

theorem scalar_advance_arithmetic (pc : Addr) :
    pc+4+4+18446744073709551276#64 = pc-332 := by
  rw [BitVec.sub_eq_add_neg,BitVec.add_assoc,BitVec.add_assoc]
  have constant : (4 : Addr)+4+18446744073709551276#64 = -(332 : Addr) := by decide +kernel
  exact congrArg (fun offset : Addr => pc+offset)
    (by simpa only [BitVec.add_assoc] using constant)

#print axioms scalar_advance_projection
#print axioms scalar_advance_arithmetic
end SDscan.Split.InlineIdent
