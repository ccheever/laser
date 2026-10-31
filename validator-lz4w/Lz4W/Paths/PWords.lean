import Lz4W.Paths.PTransfer
import Validator.Lower.Conditions
import Validator.Lower.Utf8LayerInstr

/-! [inferred] Exact decoded words used by P and a finite-trace composition
helper. Every trace still supplies its actual PCs and buffer-access bounds.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — fetch each frozen word.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine
open Split
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def pword : Nat → Instr
  | 136 => .addSub .x64 true false 12 3 (.shifted 2 .lsl 0)
  | 137 => .addSub .x64 true true 31 7 (.shifted 12 .lsl 0)
  | 138 => .branchCond 8 384
  | 139 => .addSub .x64 false false 10 2 (.shifted 7 .lsl 0)
  | 140 => .addSub .x64 true false 12 12 (.shifted 7 .lsl 0)
  | 141 => .addSub .x64 true true 31 12 (.imm 32)
  | 142 => .branchCond 3 252
  | 143 => .addSub .w32 true true 31 8 (.imm 16)
  | 144 => .branchCond 3 32
  | 152 => .addSub .x64 true false 12 3 (.shifted 10 .lsl 0)
  | 153 => .addSub .x64 true true 31 12 (.imm 16)
  | 154 => .branchCond 3 204
  | 155 => .addSub .w32 true true 31 8 (.imm 8)
  | 156 => .branchCond 2 108
  | 157 => .addSub .w32 true true 31 8 (.imm 1)
  | 158 => .branchCond 0 120
  | 159 => .addSub .w32 true true 31 8 (.imm 2)
  | 160 => .branchCond 0 124
  | 161 => .addSub .w32 true true 31 8 (.imm 4)
  | 162 => .branchCond 0 140
  | 163 => .memory true .b 12 9 (.offset 0)
  | 164 => .memory false .b 12 2 (.offset 0)
  | 165 => .memory true .b 12 9 (.offset 1)
  | 166 => .memory false .b 12 2 (.offset 1)
  | 167 => .memory true .b 12 9 (.offset 2)
  | 168 => .memory false .b 12 2 (.offset 2)
  | 169 => .memory true .b 12 9 (.offset 3)
  | 170 => .memory false .b 12 2 (.offset 3)
  | 171 => .addSub .w32 true true 31 8 (.imm 3)
  | 172 => .moveWide .x64 .movz 13 1 0
  | 173 => .moveWide .x64 .movz 14 4 0
  | 174 => .select .x64 .csel 13 13 14 0
  | 175 => .memory true .w 12 9 (.reg 13 .uxtx 0)
  | 176 => .memory false .w 12 2 (.offset 4)
  | 177 => .moveWide .x64 .movz 13 8 0
  | 178 => .addSub .x64 true false 13 13 (.shifted 8 .lsl 0)
  | 179 => .moveWide .x64 .movz 14 2 0
  | 180 => .select .x64 .csel 13 14 13 0
  | 181 => .addSub .x64 false false 9 9 (.shifted 13 .lsl 0)
  | 182 => .addSub .x64 false false 2 2 (.imm 8)
  | 183 => .memory true .x 12 9 (.post 8)
  | 184 => .memory false .x 12 2 (.post 8)
  | 185 => .addSub .x64 true true 31 2 (.shifted 10 .lsl 0)
  | 186 => .branchCond 3 (BitVec.ofInt 64 (-12))
  | 187 => .branch false 176
  | 188 => .memory true .b 12 9 (.offset 0)
  | 189 => .vecDup 0 12 none
  | 190 => .branch false 44
  | 191 => .memory true .h 12 9 (.offset 0)
  | 192 => .logical .x64 .orr false 12 12 (.shifted 12 .lsl 16)
  | 193 => .logical .x64 .orr false 12 12 (.shifted 12 .lsl 32)
  | 194 => .vecIns 64 0 12 0
  | 195 => .vecIns 64 0 12 1
  | 196 => .branch false 20
  | 197 => .memory true .w 12 9 (.offset 0)
  | 198 => .logical .x64 .orr false 12 12 (.shifted 12 .lsl 32)
  | 199 => .vecIns 64 0 12 0
  | 200 => .vecIns 64 0 12 1
  | 201 => .memory false .q 0 2 (.post 16)
  | 202 => .addSub .x64 true true 31 2 (.shifted 10 .lsl 0)
  | 203 => .branchCond 3 (BitVec.ofInt 64 (-8))
  | 204 => .branch false 108
  | 231 => .logical .x64 .orr false 2 31 (.shifted 10 .lsl 0)
  | 232 => .addSub .x64 true true 31 0 (.shifted 1 .lsl 0)
  | 233 => .branchCond 3 (BitVec.ofInt 64 (-856))
  | _ => .branchReg 30 true

def pindices : List Nat :=
  (List.range 9).map (136 + ·) ++ (List.range 53).map (152 + ·) ++ [231, 232, 233]

private theorem pwords_checked :
    pindices.all (fun j => decide (Image.instructions[j]? = some (pword j))) = true := by
  decide

theorem pword_image {j : Nat} (hj : j ∈ pindices) :
    Image.instructions[j]? = some (pword j) :=
  of_decide_eq_true (List.all_eq_true.mp pwords_checked j hj)

def execWords : List Nat → State → State
  | [], s => s
  | j :: js, s => execWords js (exec (pword j) s)

def WordTrace (c : Context) : List Nat → State → Prop
  | [], _ => True
  | j :: js, s => j ∈ pindices ∧ s.pc = pc c j ∧
      AccessSafe c.args (pword j) s ∧ WordTrace c js (exec (pword j) s)

theorem segment_execWords (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (ht : WordTrace c js s) :
    Segment c s (execWords js s) js.length := by
  induction js generalizing s with
  | nil => exact segment_refl c s
  | cons j js ih =>
    obtain ⟨hj, hpc, ha, rest⟩ := ht
    have first := segment_step_at c s hp j (pword j) (pword_image hj) hpc ha
    have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
    have tail := ih (exec (pword j) s) image rest
    simpa only [execWords, List.length_cons, Nat.add_comm 1] using
      segment_trans c s _ _ 1 js.length first tail

@[simp] theorem execWords_nil (s : State) : execWords [] s = s := rfl
@[simp] theorem execWords_cons (j : Nat) (js : List Nat) (s : State) :
    execWords (j::js) s = execWords js (exec (pword j) s) := rfl

@[simp] theorem exec_add_eq (s : State) (w : Width) (sub flags : Bool)
    (rd rn : Reg) (rhs : Operand) :
    exec (.addSub w sub flags rd rn rhs) s =
      {execAdd s w sub flags rd rn rhs with pc := s.pc + 4} := rfl

@[simp] theorem exec_logical_eq (s : State) (w : Width) (op : Logic) (inv : Bool)
    (rd rn : Reg) (rhs : Operand) :
    exec (.logical w op inv rd rn rhs) s =
      {execLogical s w op inv rd rn rhs with pc := s.pc + 4} := rfl

@[simp] theorem exec_move_eq (s : State) (w : Width) (op : MoveWide)
    (rd : Reg) (imm : BitVec 16) (amount : Nat) :
    exec (.moveWide w op rd imm amount) s =
      {execMoveWide s w op rd imm amount with pc := s.pc + 4} := rfl

@[simp] theorem exec_dup_eq (s : State) (rd rn : Reg) (index : Option Nat) :
    exec (.vecDup rd rn index) s = {execVecDup s rd rn index with pc := s.pc + 4} := rfl

@[simp] theorem exec_insert_eq (s : State) (bits : Nat) (rd rn : Reg) (index : Nat) :
    exec (.vecIns bits rd rn index) s =
      {s.writeV rd (insertLane bits (s.readV rd) index ((s.readX rn).setWidth bits))
        with pc := s.pc + 4} := rfl

@[simp] theorem exec_branch_eq (s : State) (off : Addr) :
    exec (.branch false off) s = {s with pc := s.pc + off} := rfl

@[simp] theorem exec_cond_eq (s : State) (cond : BitVec 4) (off : Addr) :
    exec (.branchCond cond off) s =
      {s with pc := if condition s.flags cond then s.pc + off else s.pc + 4} := rfl

@[simp] theorem exec_select_eq (s : State) (rd rn rm : Reg) (cond : BitVec 4) :
    exec (.select .x64 .csel rd rn rm cond) s =
      {s.writeX rd (if condition s.flags cond then s.readX rn else s.readX rm)
        with pc := s.pc + 4} := rfl

end Lz4W.Paths.P
