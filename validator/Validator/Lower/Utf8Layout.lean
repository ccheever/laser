import Validator.Showcase.Utf8Program
import Validator.Arm64.Decode

/-!
[inferred] Executable near-identity layout, without a refinement proof.
Unsupported base instructions fail explicitly. Old Lower definitions and proofs
are untouched. PCs and pool offsets below are word indices relative to entry.
-- @ref LLP 0002.003#34-producers — construct-by-construct lowering of the frozen IR.
-/
namespace Validator.Lower.Utf8Layout
open Showcase

def xr (r : XReg) : Arm64.Reg := BitVec.ofNat 5 r.val
def vr (r : VReg) : Arm64.Reg := BitVec.ofNat 5 (Utf8Program.physicalV r).val
def cc : Cmp → BitVec 4 | .eq => 0 | .ne => 1 | .lo => 3 | .ls => 9
def operand : Arg → Arm64.Operand
  | .reg r => .shifted (xr r) .lsl 0
  | .imm v => .imm (v.setWidth 64)
def cmp (c : Cond) (w : Arm64.Width := .x64) : Arm64.Instr :=
  .addSub w true true 31 (xr c.lhs) (operand c.rhs)
def offset (origin destination : Nat) : Addr := BitVec.ofNat 64 (4*destination) - BitVec.ofNat 64 (4*origin)

def lowerBase (pool : List V128) (poolStart pc : Nat) : Showcase.Instr → Except String (List Arm64.Instr)
  | .vconst d v =>
    if pool.contains v then
      .ok [.literal true (vr d) (offset pc (poolStart + 4 * pool.findIdx (· == v)))]
    else .error "missing vector constant"
  | .bin .add d a b => .ok [.addSub .x64 false false (xr d) (xr a) (operand b)]
  | .vload d a => .ok [.memory true .q (vr d) (xr a) (.offset 0)]
  | .splat d b => .ok [.vecMovi (vr d) b false]
  | .dup d r => .ok [.vecDup (vr d) (xr r) none]
  | .vbin .eq d a b => .ok [.vecCompare .eq (vr d) (vr a) (some (vr b))]
  | .vbin .gt d a b => .ok [.vecCompare .hi (vr d) (vr a) (some (vr b))]
  | .vbin .ge d a b => .ok [.vecCompare .hs (vr d) (vr a) (some (vr b))]
  | .vbin .and d a b => .ok [.vecLogical .and (vr d) (vr a) (vr b)]
  | .vbin .or d a b => .ok [.vecLogical .orr (vr d) (vr a) (vr b)]
  | .vbin .bic d a b => .ok [.vecLogical .bic (vr d) (vr a) (vr b)]
  | .vext d a b k => .ok [.vecExt (vr d) (vr a) (vr b) k.val]
  | .vshr d a k => if k.val = 0 then .ok [.vecLogical .orr (vr d) (vr a) (vr a)]
      else .ok [.vecShift false 8 (vr d) (vr a) k.val]
  | .tbl d a b => .ok [.vecTbl (vr d) (vr a) (vr b)]
  | _ => .error "base instruction outside this near-identity lowering"

def lowerInstr (pool : List V128) (poolStart pc : Nat) : FragmentExt.Instr → Except String (List Arm64.Instr)
  | .base i => lowerBase pool poolStart pc i
  | .vxor d a b => .ok [.vecLogical .eor (vr d) (vr a) (vr b)]
  | .umax d a => .ok [.vecReduce .umax (vr d) (vr a)]
  | .fmov32 d a => .ok [.vecToGP .w32 32 (xr d) (vr a) 0]
  | .andImm d a mask => .ok [.logical .x64 .and false (xr d) (xr a) (.imm mask.value)]
  | .vloadOffset d a k => .ok [.memory true .q (vr d) (xr a) (.offset (BitVec.ofNat 64 (16*k.val)))]
  | .cset32 d c => .ok [cmp c .w32, .select .w32 .csinc (xr d) 31 31 (cc c.op ^^^ 1)]

def instrSize : FragmentExt.Instr → Nat | .cset32 .. => 2 | _ => 1

/-- [inferred] Terminal bitIf has two copies of CMP/B.cond and one exit B;
all other doWhile bodies use a single bottom latch. -/
def size : FragmentExt.Stmt → Nat
  | .base _ => 0 -- Opaque old programs are rejected by this producer.
  | .skip => 0
  | .inst i => instrSize i
  | .seq a b => size a + size b
  | .ite _ .skip no => 2 + size no
  | .ite _ yes no => 3 + size yes + size no
  | .bitIf _ _ yes no => 2 + size yes + size no
  | .doWhile _ (.seq pre (.bitIf _ _ yes no)) => size pre + size yes + size no + 6
  | .doWhile _ b => size b + 2

/-- [inferred] Duplication is a layout rule, not an extra execution in the
semantics. Both copies test the post-body state and branch to the same entry. -/
def lower (pool : List V128) (poolStart : Nat) : Nat → FragmentExt.Stmt → Except String (List Arm64.Instr)
  | _, .base _ => .error "opaque embedded program: use the existing Lower producer"
  | _, .skip => .ok []
  | pc, .inst i => lowerInstr pool poolStart pc i
  | pc, .seq a b => do
    return (← lower pool poolStart pc a) ++ (← lower pool poolStart (pc + size a) b)
  | pc, .ite c .skip no => do
    return [cmp c, .branchCond (cc c.op) (offset (pc+1) (pc+2+size no))] ++
      (← lower pool poolStart (pc+2) no)
  | pc, .ite c yes no => do
    let noPC := pc+3+size yes
    return [cmp c, .branchCond (cc c.op ^^^ 1) (offset (pc+1) noPC)] ++
      (← lower pool poolStart (pc+2) yes) ++
      [.branch false (offset (noPC-1) (noPC+size no))] ++ (← lower pool poolStart noPC no)
  | pc, .bitIf r k yes no => do
    let yesPC := pc+2+size no
    return [.testBranch true (xr r) k.val (offset pc yesPC)] ++
      (← lower pool poolStart (pc+1) no) ++
      [.branch false (offset (yesPC-1) (yesPC+size yes))] ++ (← lower pool poolStart yesPC yes)
  | pc, .doWhile c (.seq pre (.bitIf r k yes no)) => do
    let testPC := pc+size pre
    let noLatch := testPC+1+size no
    let yesPC := noLatch+3
    let yesLatch := yesPC+size yes
    return (← lower pool poolStart pc pre) ++
      [.testBranch true (xr r) k.val (offset testPC yesPC)] ++
      (← lower pool poolStart (testPC+1) no) ++
      [cmp c, .branchCond (cc c.op) (offset (noLatch+1) pc),
       .branch false (offset (noLatch+2) (yesLatch+2))] ++
      (← lower pool poolStart yesPC yes) ++
      [cmp c, .branchCond (cc c.op) (offset (yesLatch+1) pc)]
  | pc, .doWhile c b => do
    return (← lower pool poolStart pc b) ++
      [cmp c, .branchCond (cc c.op) (offset (pc+size b+1) pc)]
termination_by _ stmt => sizeOf stmt

def intended : Except String (List Arm64.Instr) := do
  return (← lower Utf8Program.pool (size Utf8Program.program + 1) 0 Utf8Program.program) ++ [.branchReg 30 true]
end Validator.Lower.Utf8Layout
