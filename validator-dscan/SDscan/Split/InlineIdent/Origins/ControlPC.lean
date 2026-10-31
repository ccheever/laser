import SDscan.Split.InlineIdent.Origins.NodeFacts
import SDscan.Split.InlineIdent.Origins.EdgeHomes

/-! [inferred] Actual located PCs determine which checked control edge is followed.
-- @ref LLP 0002.003#34-producers — relative control arithmetic is independent of memory data.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def originTaken (instruction : Instr) (s : Arm64.State) : Bool :=
  match instruction with
  | .branchCond cond _ => Arm64.condition s.flags cond
  | .compareBranch width nonzero r _ => (s.read width r != 0) == nonzero
  | .testBranch nonzero r bit _ => (s.readX r).getLsbD bit == nonzero
  | _ => false

def originRelativePC (base : Addr) (index : Nat) (instruction : Instr) (s : Arm64.State) : Addr :=
  match instruction with
  | .branch _ offset => BitVec.ofNat 64 (4*index)+offset
  | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset =>
      BitVec.ofNat 64 (4*index)+(if originTaken instruction s then offset else 4)
  | .branchReg r _ => s.readX r-base
  | _ => BitVec.ofNat 64 (4*index)+4

theorem origin_relative_pc (base : Addr) (index : Nat) (instruction : Instr) (s : Arm64.State)
    (pc : s.pc = base+BitVec.ofNat 64 (4*index)) :
    (Arm64.exec instruction s).pc = base+originRelativePC base index instruction s := by
  cases instruction with
  | branch link offset => cases link <;> simp [Arm64.exec,originRelativePC,pc,BitVec.add_assoc]
  | branchCond cond offset =>
    cases choice : Arm64.condition s.flags cond <;>
      simp [Arm64.exec,originRelativePC,originTaken,choice,pc,BitVec.add_assoc]
  | compareBranch width nonzero r offset =>
    simp only [Arm64.exec,originRelativePC,originTaken,pc]
    split <;> simp_all [BitVec.add_assoc]
  | testBranch nonzero r bit offset =>
    cases choice : (s.readX r).getLsbD bit == nonzero <;>
      simp [Arm64.exec,originRelativePC,originTaken,choice,pc,BitVec.add_assoc]
  | branchReg r returned =>
    change s.readX r = base+(s.readX r-base)
    bv_omega
  | _ =>
    change s.pc+4 = base+(BitVec.ofNat 64 (4*index)+4)
    rw [pc]
    bv_omega

theorem origin_relative_index (base : Addr) (index next : Nat) (instruction : Instr) (s : Arm64.State)
    (bound : next < 4359) (pc : s.pc = base+BitVec.ofNat 64 (4*index))
    (nextPC : (Arm64.exec instruction s).pc = base+BitVec.ofNat 64 (4*next)) :
    (originRelativePC base index instruction s).toNat/4 = next := by
  have equal : originRelativePC base index instruction s = BitVec.ofNat 64 (4*next) := by
    rw [origin_relative_pc base index instruction s pc] at nextPC
    bv_omega
  rw [equal,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  omega

#print axioms origin_relative_index
end SDscan.Split.InlineIdent
