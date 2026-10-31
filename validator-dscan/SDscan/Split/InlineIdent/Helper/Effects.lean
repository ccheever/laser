import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Loads
import SDscan.Split.InlineIdent.Helper.Hit
import SDscan.Split.InlineIdent.Helper.Reserved
import Validator.Lower.Utf8LayerLinear

/-! [inferred] Frames for one real vector iteration, independent of its bytes.
-- @ref LLP 0002.003#34-producers — make the temporary write set explicit.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem block_length : blockCode.length = 24 := by decide +kernel

theorem block_pc (s : Arm64.State) : (Lower.execList blockCode s).pc = s.pc+96 := by
  have readonly : blockCode.all Lower.Utf8Layer.ReadOnly = true := by decide +kernel
  have straight : blockCode.all Lower.Utf8Layer.Straight = true := by decide +kernel
  have value := (Lower.Utf8Layer.straight_effect blockCode readonly straight s).2
  rw [block_length] at value
  exact value

theorem block_gp (s : Arm64.State) (r : Fin 31)
    (r0 : r.val ≠ 0) (r8 : r.val ≠ 8) (r17 : r.val ≠ 17) :
    (Lower.execList blockCode s).x r = s.x r := by
  have nr0 : r ≠ 0 := by intro h; subst r; exact r0 rfl
  have nr8 : r ≠ 8 := by intro h; subst r; exact r8 rfl
  have nr17 : r ≠ 17 := by intro h; subst r; exact r17 rfl
  simp [blockCode,loadCode,classifierCode,maskCode,targetCode,
    Lower.compare_value,Lower.shrn_value,Arm64.execVecLogical,Arm64.execAdd,
    Arm64.execLogical,Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,
    Arm64.State.writeV,r0,r8,r17,nr0,nr8,nr17]

theorem block_constants (s : Arm64.State) (constants : Constants s) :
    Constants (Lower.execList blockCode s) := by
  simpa [blockCode,loadCode,classifierCode,maskCode,targetCode,
    Lower.compare_value,Lower.shrn_value,Arm64.execVecLogical,Arm64.execAdd,
    Arm64.execLogical,Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.writeX,
    Arm64.State.writeV,Constants,
    show (16 : Fin 32).val = 16 from rfl,show (17 : Fin 32).val = 17 from rfl,
    show (18 : Fin 32).val = 18 from rfl,show (19 : Fin 32).val = 19 from rfl,
    show (20 : Fin 32).val = 20 from rfl,show (21 : Fin 32).val = 21 from rfl,
    show (22 : Fin 32).val = 22 from rfl] using constants

def againCode : List Arm64.Instr := (targetCode.toList.drop 34).take 3
def hitBranch : Arm64.Instr := (targetCode[34]?).getD (.branch false 0)

theorem again_cursor (s : Arm64.State) :
    (Lower.execList againCode s).x 11 = s.x 11+16 := by
  simp [againCode,targetCode,Arm64.execAdd,Arm64.State.read,Arm64.State.write,
    Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Lower.add_value,
    show (11 : Fin 31).val = 11 from rfl]

theorem again_pc (s : Arm64.State) (zero : s.x 0 = 0) :
    (Lower.execList againCode s).pc = s.pc-96 := by
  simp [againCode,targetCode,Arm64.exec,Arm64.State.read,Arm64.Width.bits,
    Arm64.State.readX,zero]
  bv_omega

theorem again_gp (s : Arm64.State) (r : Fin 31) (r5 : r.val ≠ 11) :
    (Lower.execList againCode s).x r = s.x r := by
  have nr5 : r ≠ 11 := by intro h; subst r; exact r5 rfl
  simp [againCode,targetCode,Arm64.execAdd,Arm64.State.read,Arm64.State.write,
    Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Lower.add_value,r5,nr5]

theorem again_constants (s : Arm64.State) (constants : Constants s) :
    Constants (Lower.execList againCode s) := by
  simpa [againCode,targetCode,Arm64.execAdd,Arm64.State.read,Arm64.State.write,
    Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,Arm64.operand,Constants] using constants

theorem hit_branch_pc (s : Arm64.State) (nonzero : s.x 0 ≠ 0) :
    (Arm64.exec hitBranch s).pc = s.pc+12 := by
  simp [hitBranch,targetCode,Arm64.exec,Arm64.State.read,Arm64.Width.bits,
    Arm64.State.readX,nonzero,show (0 : Fin 31).val = 0 from rfl]
  exact nonzero

#print axioms block_gp
#print axioms block_constants
end SDscan.Split.InlineIdent.Helper
