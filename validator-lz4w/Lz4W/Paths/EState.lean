import Lz4W.Paths.EExec

/-! [inferred] Scalar-state helpers, kept in E for later hoisting.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — scalar paths preserve the common memory/history frame.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

@[simp] theorem fin31_0 : (0 : Fin 31).val = 0 := rfl
@[simp] theorem fin31_1 : (1 : Fin 31).val = 1 := rfl
@[simp] theorem fin31_2 : (2 : Fin 31).val = 2 := rfl
@[simp] theorem fin31_3 : (3 : Fin 31).val = 3 := rfl
@[simp] theorem fin31_4 : (4 : Fin 31).val = 4 := rfl
@[simp] theorem fin31_5 : (5 : Fin 31).val = 5 := rfl
@[simp] theorem fin31_6 : (6 : Fin 31).val = 6 := rfl
@[simp] theorem fin31_7 : (7 : Fin 31).val = 7 := rfl
@[simp] theorem fin31_8 : (8 : Fin 31).val = 8 := rfl
@[simp] theorem fin31_9 : (9 : Fin 31).val = 9 := rfl
@[simp] theorem fin31_10 : (10 : Fin 31).val = 10 := rfl
@[simp] theorem fin31_11 : (11 : Fin 31).val = 11 := rfl
@[simp] theorem fin31_12 : (12 : Fin 31).val = 12 := rfl
@[simp] theorem fin31_13 : (13 : Fin 31).val = 13 := rfl
@[simp] theorem fin31_14 : (14 : Fin 31).val = 14 := rfl
@[simp] theorem fin31_15 : (15 : Fin 31).val = 15 := rfl
@[simp] theorem fin31_16 : (16 : Fin 31).val = 16 := rfl
@[simp] theorem fin31_17 : (17 : Fin 31).val = 17 := rfl
@[simp] theorem fin31_30 : (30 : Fin 31).val = 30 := rfl

theorem scalar_inv (c : Context) (cut next : Cut) (a b : Abstract.State) (s t : State)
    (h : LoopInv c cut a s) (k : Nat) (seg : Segment c s t k)
    (pos : b.pos ≤ c.args.n) (out : b.out = a.out) (last : b.lastMatch = a.lastMatch)
    (mem : t.mem = s.mem) (loc : AtCut c next t) (phase : PhaseAt next b.phase)
    (guards : CutFacts c next b t) (regs : Cursors c next b t) (preg : PhaseRegs c b t)
    (ans : Abstract.resume c.input c.args.cap b = Abstract.resume c.input c.args.cap a) :
    LoopInv c next b t where
  limits := h.limits
  position := pos
  capacity := by rw [out]; exact h.capacity
  lastBound := by rw [last]; intro start hs; rw [out]; exact h.lastBound start hs
  location := loc
  phase := phase
  guards := guards
  scalars := regs
  phaseRegs := preg
  source := by rw [mem]; exact h.source
  historyBytes := by rw [mem, out]; exact h.historyBytes
  image := by rw [mem]; exact h.image
  frame := frame_trans h.frame seg.frame
  abi := abi_trans h.abi seg.abi
  answer := ans.trans h.answer

@[simp] theorem cmp64_eq (a b : BitVec 64) :
    condition (addWithCarry a (~~~b) true).2 0 = (a == b) := by
  rw [condition_eq, sub_zero]

@[simp] theorem cmp64_hs (a b : BitVec 64) :
    condition (addWithCarry a (~~~b) true).2 2 = decide (b.toNat ≤ a.toNat) := by
  rw [condition_hs, sub_carry64]; rfl

@[simp] theorem cmp64_ls (a b : BitVec 64) :
    condition (addWithCarry a (~~~b) true).2 9 = decide (a.toNat ≤ b.toNat) :=
  Lower.condition_sub .ls a b

@[simp] theorem cmp64_hi (a b : BitVec 64) :
    condition (addWithCarry a (~~~b) true).2 8 = decide (b.toNat < a.toNat) := by
  have hs := cmp64_ls a b
  have hc : condition (addWithCarry a (~~~b) true).2 8 =
      !condition (addWithCarry a (~~~b) true).2 9 := by
    simp only [condition_hi, condition_ls, Bool.not_not]
  rw [hc, hs]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.not_eq_true', decide_eq_false_iff_not, decide_eq_true_eq]
  omega

theorem exec_ccmp (s : State) (w : Width) (rn : Reg) (rhs : Operand)
    (cond nzcv : BitVec 4) : exec (.condCompare w true rn rhs cond nzcv) s =
      {s with
        flags := (if condition s.flags cond then
          (addWithCarry (s.read w rn) (~~~operand s w rhs) true).2 else flagsOfBits nzcv)
        pc := s.pc+4} := rfl

@[simp] theorem operand_shift0 (s : State) (w : Width) (r : Reg) :
    operand s w (.shifted r .lsl 0) = s.read w r :=
  BitVec.shiftLeft_zero (s.read w r)

theorem exec_mem_eq (i : Instr) (s : State) (h : Conformance.stores i s = []) :
    (exec i s).mem = s.mem := by
  funext p
  apply Conformance.exec_frame
  simp [h]

#print axioms scalar_inv
end Lz4W.Paths.E
