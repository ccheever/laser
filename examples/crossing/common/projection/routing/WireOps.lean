-- @ref LLP 0049.017.014#chunk-contracts
import WireValues

namespace Wires
open O2.ISA Arm64
set_option maxHeartbeats 1800000

-- Any register assignment is allowed. No special role for argument,
-- scratch or callee-save registers until the boundary is checked.
inductive Op where
  | move (small : Bool) (d x : R)
  | sub (d : Option R) (x y : R)
  | sel (small rev : Bool) (d x y : R)

def width (small : Bool) : Width := if small then .W32 else .W64
def cc (rev : Bool) : CondCode := if rev then .CS else .CC

def Op.inst : Op → Instr
  | .move m d x => .logicalShift (width m) .ORR (.gpr d) .xzr (.gpr x) .LSL 0
  | .sub d x y => .addSubShift .W32 .SUBS (d.map Reg.gpr |>.getD .xzr) (.gpr x) (.gpr y) .LSL 0
  | .sel m rev d x y => .condSelect (width m) .CSEL (.gpr d) (.gpr x) (.gpr y) (cc rev)

def lane (small : Bool) (x : V) := if small then cut x else x
def choose (q : State) (rev : Bool) (x y : V) := if rev then pick q y x else pick q x y

def applyOp (q : State) : Op → State
  | .move m d x => q.put d (lane m (q.reg x))
  | .sub none x y => q.compare x y
  | .sub (some d) x y => (q.compare x y).put d (.minus (q.reg x) (q.reg y))
  | .sel m rev d x y => q.put d (choose q rev (lane m (q.reg x)) (lane m (q.reg y)))

def Op.allowed : Op → Bool
  | .move _ d x => d != 31#5 && x != 31#5
  | .sub d x y => d != some 31#5 && x != 31#5 && y != 31#5
  | .sel _ _ d x y => d != 31#5 && x != 31#5 && y != 31#5

variable {s t : K} {q : State}

local macro "regs" : tactic =>
  `(tactic| (intro cpu pc; simp only [Op.inst,width,execInstPure,execLogicalShift,execCondSelect,CpuState.writeReg,
              CpuState.readReg,CpuState.readReg32,CpuState.readReg64,CpuState.writeReg64,
              beq_iff_eq, *,ite_false,ite_true]; rfl))

theorem move (h : Models s q t) (small : Bool) (d x : R)
    (ok : (Op.move small d x).allowed) :
    Does (Op.move small d x).inst t (t.set d ((lane small (q.reg x)).eval s)) := by
  simp only [Op.allowed,Bool.and_eq_true,bne_iff_ne] at ok
  obtain ⟨hd,hx⟩ := ok
  cases small
  · refine result (0 ||| (t.x x <<< 0)) (by regs) ?_
    simp [lane,h.regs]
  refine result (narrow (narrow (0 ||| widen (low (narrow (t.x x)) <<< 0)))) (by regs) ?_
  simp [lane,cutValue,h.regs,narrow,lowWiden]

theorem select (h : Models s q t) (m rev : Bool) (d x y : R)
    (ok : (Op.sel m rev d x y).allowed) :
    Does (Op.sel m rev d x y).inst t
      (t.set d ((choose q rev (lane m (q.reg x)) (lane m (q.reg y))).eval s)) := by
  simp only [Op.allowed,Bool.and_eq_true,bne_iff_ne] at ok
  obtain ⟨⟨hd,hx⟩,hy⟩ := ok
  have value : (q.test s) ↔ (!t.flags.c) = true := h.flag.symm
  cases m <;> cases rev
  · refine result (if !t.flags.c then t.x x else t.x y) (by regs) ?_
    simp only [choose,lane,Bool.false_eq_true,ite_false,chosen,value,h.regs]
  · refine result (if t.flags.c then t.x x else t.x y) (by regs) ?_
    simp only [choose,lane,Bool.false_eq_true,ite_false,ite_true,chosen,value,h.regs]
    cases t.flags.c <;> rfl
  · refine result (narrow (if !t.flags.c then narrow (t.x x) else narrow (t.x y)))
      (by regs) ?_
    simp only [choose,lane,Bool.false_eq_true,ite_false,ite_true,chosen,value,cutValue,h.regs]
    cases t.flags.c <;> simp [narrow,lowWiden]
  refine result (narrow (if t.flags.c then narrow (t.x x) else narrow (t.x y)))
    (by regs) ?_
  simp only [choose,lane,ite_true,chosen,value,cutValue,h.regs]
  cases t.flags.c <;> simp [narrow,lowWiden]

theorem works (h : Models s q t) (op : Op) (ok : op.allowed) :
    ∃ u, Does op.inst t u ∧ Models s (applyOp q op) u := by
  cases op with
  | move m d x => exact ⟨_,move h m d x ok,h.put _ _⟩
  | sel m rev d x y => exact ⟨_,select h m rev d x y ok,h.put _ _⟩
  | sub d i j =>
    let x := low (narrow (t.x i))
    let y := low (widen (low (narrow (t.x j)) <<< 0))
    cases d with
    | none =>
      refine ⟨_,?_,h.compare i j⟩
      change Does (Op.sub none i j).inst t (t.compare (t.w i) (t.w j))
      intro v pc
      simp only [Op.allowed,Bool.and_eq_true,bne_iff_ne,ne_eq] at ok
      obtain ⟨⟨hd,hx⟩,hy⟩ := ok
      simp only [Op.inst,Option.map,Option.getD,execInstPure,execAddSubShift,CpuState.writeReg,CpuState.readReg,
        CpuState.readReg32,CpuState.readReg64,CpuState.writeReg64,beq_iff_eq, *,ite_false]
      change K.place (t.compare x y) v (pc+4) = _
      simp only [x,y,narrow,lowWiden,BitVec.shiftLeft_zero]
      rfl
    | some d =>
      refine ⟨_,?_,(h.compare i j).put d (.minus (q.reg i) (q.reg j))⟩
      intro v pc
      simp only [Op.allowed,Bool.and_eq_true,bne_iff_ne,ne_eq,Option.some.injEq] at ok
      obtain ⟨⟨hd,hx⟩,hy⟩ := ok
      simp only [Op.inst,Option.map,Option.getD,execInstPure,execAddSubShift,CpuState.writeReg,CpuState.readReg,
        CpuState.readReg32,CpuState.readReg64,CpuState.writeReg64,beq_iff_eq, *,ite_false]
      change K.place ((t.compare x y).set d (narrow (widen
        (AddWithCarry32 x (~~~y) true).1))) v (pc+4) = _
      simp only [sub32,x,y,narrow,lowWiden,BitVec.shiftLeft_zero,V.eval,h.regs]
      rfl

end Wires
