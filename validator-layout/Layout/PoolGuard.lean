import Layout.UseChecker

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] price the lexer's one pool access with its concrete range-test recipe before requiring general interval analysis.
namespace Layout.AddressUse
open Validator Arm64

set_option backward.isDefEq.respectTransparency false

def move (rd rn : Reg) : Instr := .logical .x64 .orr false rd 31 (.shifted rn .lsl 0)

@[local simp] theorem exec_csinc (s : Arm64.State) (rd rn rm : Reg) (cond : BitVec 4) :
    exec (.select .x64 .csinc rd rn rm cond) s =
      {s.write .x64 rd (if condition s.flags cond then s.read .x64 rn else s.read .x64 rm+1)
        with pc := s.pc+4} := rfl

@[local simp] theorem exec_multiply (s : Arm64.State) (rd rn rm ra : Reg) :
    exec (.multiply .x64 false rd rn rm ra) s =
      {s.write .x64 rd (s.read .x64 ra+s.read .x64 rn*s.read .x64 rm) with pc := s.pc+4} := rfl

@[local simp] theorem exec_adr (s : Arm64.State) (rd : Reg) (off : Addr) :
    exec (.adr false rd off) s = {s.writeX rd (s.pc+off) with pc := s.pc+4} := rfl

def guardRecipe : List Instr :=
  [move 0 9, .moveWide .x64 .movz 1 309 0,
   .addSub .x64 true true 31 0 (.shifted 1 .lsl 0), .select .x64 .csinc 0 31 31 2]

theorem unsigned_guard (index : Addr) :
    (if condition (addWithCarry index (~~~(309#64)) true).2 2 then 0#64 else 1) ≠ 0 ↔
      index.toNat < 309 := by
  change (if (addWithCarry index (~~~(309#64)) true).2.c then 0#64 else 1) ≠ 0 ↔ _
  rw [Lower.sub_carry index (309#64)]
  by_cases ge : 309 ≤ index.toNat
  · simp [BitVec.le_def, ge]
  · simp [BitVec.le_def, ge]
    omega

theorem guard_value (s : Arm64.State) :
    (Lower.execList guardRecipe s).x 0 =
      if condition (addWithCarry (s.x 9) (~~~(309#64)) true).2 2 then 0 else 1 := by
  simp [guardRecipe, move, Lower.execList,
    Lower.exec_add, Lower.exec_logical, Lower.exec_wide, execAdd, execLogical, execMoveWide,
    operand, shift, State.read, State.write, State.readX, State.writeX, Width.bits,
    BitVec.shiftLeft_zero]

theorem guard_index_unchanged (s : Arm64.State) : (Lower.execList guardRecipe s).x 9 = s.x 9 := by
  simp [guardRecipe, move, Lower.execList,
    Lower.exec_add, Lower.exec_logical, Lower.exec_wide, execAdd, execLogical, execMoveWide,
    operand, shift, State.read, State.write, State.readX, State.writeX, Width.bits]
  intro impossible
  change 9 = 1 at impossible
  omega

theorem guard_sound (s : Arm64.State) (passes : (Lower.execList guardRecipe s).x 0 ≠ 0) :
    ((Lower.execList guardRecipe s).x 9).toNat < 309 := by
  rw [guard_index_unchanged]
  exact (unsigned_guard (s.x 9)).mp ((guard_value s).symm ▸ passes)

def poolPrefix (off : Addr) : List Instr :=
  [move 0 9, .moveWide .x64 .movz 1 1 0,
    .multiply .x64 false 0 0 1 31, .adr false 1 off,
    .addSub .x64 false false 0 1 (.shifted 0 .lsl 0)]

theorem pool_prefix_address (s : Arm64.State) (off : Addr) :
    (Lower.execList (poolPrefix off) s).readX 0 = (s.pc+12+off)+s.x 9 := by
  simp [poolPrefix, move, Lower.execList,
    Lower.exec_add, Lower.exec_logical, Lower.exec_wide, execAdd, execLogical, execMoveWide,
    operand, shift, State.read, State.write, State.readX, State.writeX, Width.bits,
    addWithCarry_zero, BitVec.shiftLeft_zero, BitVec.add_assoc]

theorem pool_prefix_guard (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (s t : Arm64.State) (off : Addr) (atPool : p.oldPool = s.pc+12+off)
    (largeEnough : 309 ≤ p.poolBytes) (bound : (s.x 9).toNat < 309) :
    Guards p resume (.memory true .b 0 0 (.offset 0)) (.memory true .b 0 0 (.offset 0))
      .poolLoad (Lower.execList (poolPrefix off) s) t := by
  refine ⟨(s.x 9).toNat, ?_, ?_⟩
  · change (Lower.execList (poolPrefix off) s).readX 0 + (0#64) = _
    rw [pool_prefix_address]
    simp [atPool]
  · change (s.x 9).toNat+1 ≤ p.poolBytes
    omega

end Layout.AddressUse
