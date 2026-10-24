import Validator.Arm64.Decode
import Validator.Arm64.Memory
import Validator.Arm64.Neon

namespace Validator.Arm64

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] execution is total; only decoding can refuse a step.
private def execData (i : Instr) (s : State) : State :=
  match i with
  | .addSub w sub flags rd rn rhs => execAdd s w sub flags rd rn rhs
  | .logical w op inv rd rn rhs => execLogical s w op inv rd rn rhs
  | .moveWide w op rd imm amount => execMoveWide s w op rd imm amount
  | .bitfield w signed rd rn r t => execBitfield s w signed rd rn r t
  | .shiftVar w op rd rn rm =>
    let amount := (s.read w rm) &&& BitVec.ofNat w.bits (w.bits-1)
    s.write w rd (shift op (s.read w rn) amount.toNat)
  | .multiply w sub rd rn rm ra =>
    let product := s.read w rn * s.read w rm
    s.write w rd (if sub then s.read w ra - product else s.read w ra + product)
  | .adr page rd off => s.writeX rd ((if page then s.pc &&& ~~~(4095#64) else s.pc) + off)
  | .condCompare w sub rn rhs cond nzcv =>
    let (_, f) := addWithCarry (s.read w rn) (if sub then ~~~(operand s w rhs) else operand s w rhs) sub
    { s with flags := if condition s.flags cond then f else flagsOfBits nzcv }
  | .select w op rd rn rm cond =>
    let b := s.read w rm
    let other := match op with | .csel => b | .csinc => b + 1 | .csinv => ~~~b | .csneg => -b
    s.write w rd (if condition s.flags cond then s.read w rn else other)
  | .bit w op rd rn => execBit s w op rd rn
  | .memory load size rt rn addr => execMemory s load size rt rn addr
  | .pair load w rt rt2 rn addr => execPair s load w rt rt2 rn addr
  | .literal vector rt off => execLiteral s vector rt off
  | .vecMovi rd imm dOnly => execVecMovi s rd imm dOnly
  | .vecDup rd rn index => execVecDup s rd rn index
  | .vecTbl rd table indices => execVecTbl s rd table indices
  | .vecCompare op rd rn rm => execVecCompare s op rd rn rm
  | .vecLogical op rd rn rm => execVecLogical s op rd rn rm
  | .vecShift left bits rd rn amount => execVecShift s left bits rd rn amount
  | .vecShrn rd rn amount => execVecShrn s rd rn amount
  | .vecReduce op rd rn => execVecReduce s op rd rn
  | .vecToGP w bits rd rn index => s.write w rd ((lane bits (s.readV rn) index).setWidth w.bits)
  | .vecIns bits rd rn index => s.writeV rd (insertLane bits (s.readV rd) index ((s.readX rn).setWidth bits))
  | .vecExt rd rn rm off =>
    s.writeV rd (((s.readV rm ++ s.readV rn) >>> (8*off)).setWidth 128)
  | _ => s

def exec (i : Instr) (s : State) : State :=
  let next := s.pc + 4
  match i with
  | .branch link off =>
    let t := if link then s.writeX 30 next else s
    { t with pc := s.pc + off }
  | .branchCond cond off => { s with pc := if condition s.flags cond then s.pc + off else next }
  | .compareBranch w nonzero rt off =>
    { s with pc := if (s.read w rt != 0) == nonzero then s.pc + off else next }
  | .testBranch nonzero rt bit off =>
    { s with pc := if (s.readX rt).getLsbD bit == nonzero then s.pc + off else next }
  | .branchReg rn _ => { s with pc := s.readX rn }
  | _ => { execData i s with pc := next }

/-- [inferred] Instruction fetch reads four little-endian bytes at PC; no alignment fault. -/
def step (s : State) : Option State := do
  let i ← decode (s.mem.readLE s.pc 4)
  return exec i s

/-- [inferred] Exactly n instructions, not a termination detector; run 0 preserves state. -/
def run : Nat → State → Option State
  | 0, s => some s
  | n+1, s => do run n (← step s)

end Validator.Arm64
