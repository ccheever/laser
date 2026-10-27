import Layout.RegisterRelation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] unchanged arithmetic may read scalar data but cannot inspect an opaque address.
namespace Layout.AddressUse
open Validator Arm64

def operandRegs : Operand → List Reg
  | .imm _ => []
  | .shifted r .. | .extended r .. => [r]

structure Effect where
  inputs : List Reg
  output : Option Reg

def pureEffect : Instr → Option Effect
  | .addSub _ _ _ d a b | .logical _ _ _ d a b => some ⟨a::operandRegs b, some d⟩
  | .moveWide _ op d _ _ => some ⟨match op with | .movk => [d] | _ => [], some d⟩
  | .bitfield _ _ d a .. | .bit _ _ d a => some ⟨[a], some d⟩
  | .shiftVar _ _ d a b => some ⟨[a,b], some d⟩
  | .multiply _ _ d a b c => some ⟨[a,b,c], some d⟩
  | .condCompare _ _ a b .. => some ⟨a::operandRegs b, none⟩
  | .select _ _ d a b _ => some ⟨[a,b], some d⟩
  | .vecToGP _ _ d .. => some ⟨[], some d⟩
  | .vecDup _ a none | .vecIns _ _ a _ => some ⟨[a], none⟩
  | .vecMovi .. | .vecDup _ _ (some _) | .vecTbl .. | .vecCompare ..
  | .vecLogical .. | .vecShift .. | .vecShrn .. | .vecReduce .. | .vecExt .. => some ⟨[], none⟩
  | _ => none

def scalarInputs (e : Env) (rs : List Reg) : Bool :=
  rs.all fun r => tag e r == .data

def checkPure (e : Env) (i : Instr) : Bool :=
  match pureEffect i with
  | some effect => scalarInputs e effect.inputs
  | none => false

def afterPure (e : Env) (i : Instr) : Env :=
  match pureEffect i with
  | some ⟨_, some rd⟩ => set e rd .data
  | _ => e

variable {resume : Addr → Addr → Prop} {oldPool newPool : Addr}
  {memory : Mem → Mem → Prop} {e : Env} {s t : Arm64.State}

theorem scalarInputs_sound (e : Env) (rs : List Reg) (checked : scalarInputs e rs = true)
    (r : Reg) (member : r ∈ rs) : tag e r = .data := by
  have h := List.all_eq_true.mp checked r member
  exact beq_iff_eq.mp h

theorem operand_equal (h : Related resume oldPool newPool memory e s t)
    (b : Operand) (w : Width) (checked : scalarInputs e (operandRegs b) = true) :
    operand s w b = operand t w b := by
  cases b with
  | imm v => rfl
  | shifted r op amount =>
    simp only [operand]
    rw [h.read_width r (scalarInputs_sound _ _ checked r (by simp [operandRegs])) w]
  | extended r ext amount =>
    simp only [operand]
    rw [h.read_data r (scalarInputs_sound _ _ checked r (by simp [operandRegs]))]

theorem pure_sound (h : Related resume oldPool newPool memory e s t)
    (i : Instr) (checked : checkPure e i = true) :
    Related resume oldPool newPool memory (afterPure e i) (exec i s) (exec i t) := by
  cases i <;> try { simp [checkPure, pureEffect] at checked }
  case addSub w sub flags d a b =>
    simp only [checkPure, pureEffect, scalarInputs, List.all_cons, Bool.and_eq_true,
      beq_iff_eq] at checked
    have hb := operand_equal h b w checked.2
    simp only [afterPure, pureEffect, Lower.exec_add, execAdd]
    rw [h.read_width a checked.1 w _, hb]
    clear checked hb
    cases flags <;> simp only [Bool.false_eq_true, ite_false, ite_true]
    · exact (h.write_width _ _ _ _).pc _ _
    · exact ((h.write_width d w
        (addWithCarry (t.read w a (match b with | .shifted .. => false | _ => true))
          (if sub then ~~~operand t w b else operand t w b) sub).1
        ((match b with | .shifted .. => false | _ => true) && !true)).withFlags
        (addWithCarry (t.read w a (match b with | .shifted .. => false | _ => true))
          (if sub then ~~~operand t w b else operand t w b) sub).2).pc _ _
  case logical w op inv d a b =>
    simp only [checkPure, pureEffect, scalarInputs, List.all_cons, Bool.and_eq_true,
      beq_iff_eq] at checked
    have hb := operand_equal h b w checked.2
    simp only [afterPure, pureEffect, Lower.exec_logical, execLogical]
    rw [h.read_width a checked.1 w, hb]
    split
    · exact ((h.write_width _ _ _ _).withFlags _).pc _ _
    · exact (h.write_width _ _ _ _).pc _ _
  case moveWide w op d imm amount =>
    cases op <;> simp only [afterPure, pureEffect, Lower.exec_wide, execMoveWide]
    · exact (h.write_width _ _ _).pc _ _
    · exact (h.write_width _ _ _).pc _ _
    · have hd : tag e d = .data := by simpa [checkPure, pureEffect, scalarInputs] using checked
      rw [h.read_width d hd w]
      exact (h.write_width _ _ _).pc _ _
  case bitfield w signed d a r u =>
    have ha : tag e a = .data := by simpa [checkPure, pureEffect, scalarInputs] using checked
    simp only [afterPure, pureEffect, Lower.exec_bitfield, execBitfield]
    rw [h.read_width a ha w]
    exact (h.write_width _ _ _).pc _ _
  case shiftVar w op d a b =>
    have typed : tag e a = .data ∧ tag e b = .data := by
      simpa [checkPure, pureEffect, scalarInputs] using checked
    change Related _ _ _ _ (set e d .data)
      {s.write w d (shift op (s.read w a) ((s.read w b) &&& BitVec.ofNat w.bits (w.bits-1)).toNat) with pc := s.pc+4}
      {t.write w d (shift op (t.read w a) ((t.read w b) &&& BitVec.ofNat w.bits (w.bits-1)).toNat) with pc := t.pc+4}
    rw [h.read_width a typed.1 w, h.read_width b typed.2 w]
    exact (h.write_width _ _ _).pc _ _
  case multiply w sub d a b c =>
    have typed : tag e a = .data ∧ tag e b = .data ∧ tag e c = .data := by
      simpa [checkPure, pureEffect, scalarInputs, and_assoc] using checked
    change Related _ _ _ _ (set e d .data)
      {s.write w d (if sub then s.read w c-s.read w a*s.read w b else s.read w c+s.read w a*s.read w b) with pc := s.pc+4}
      {t.write w d (if sub then t.read w c-t.read w a*t.read w b else t.read w c+t.read w a*t.read w b) with pc := t.pc+4}
    rw [h.read_width a typed.1 w, h.read_width b typed.2.1 w, h.read_width c typed.2.2 w]
    exact (h.write_width _ _ _).pc _ _
  case condCompare w sub a b cond nzcv =>
    simp only [checkPure, pureEffect, scalarInputs, List.all_cons, Bool.and_eq_true,
      beq_iff_eq] at checked
    have hb := operand_equal h b w checked.2
    change Related _ _ _ _ e
      {s with flags := if condition s.flags cond then (addWithCarry (s.read w a) (if sub then ~~~operand s w b else operand s w b) sub).2 else flagsOfBits nzcv, pc := s.pc+4}
      {t with flags := if condition t.flags cond then (addWithCarry (t.read w a) (if sub then ~~~operand t w b else operand t w b) sub).2 else flagsOfBits nzcv, pc := t.pc+4}
    rw [h.read_width a checked.1 w, hb, h.flags]
    exact (h.withFlags (if condition t.flags cond then
      (addWithCarry (t.read w a) (if sub then ~~~operand t w b else operand t w b) sub).2
      else flagsOfBits nzcv)).pc (s.pc+4) (t.pc+4)
  case select w op d a b cond =>
    have typed : tag e a = .data ∧ tag e b = .data := by
      simpa [checkPure, pureEffect, scalarInputs] using checked
    clear checked
    change Related _ _ _ _ (set e d .data)
      {s.write w d (if condition s.flags cond then s.read w a else
        match op with | .csel => s.read w b | .csinc => s.read w b+1 | .csinv => ~~~s.read w b | .csneg => -s.read w b) with pc := s.pc+4}
      {t.write w d (if condition t.flags cond then t.read w a else
        match op with | .csel => t.read w b | .csinc => t.read w b+1 | .csinv => ~~~t.read w b | .csneg => -t.read w b) with pc := t.pc+4}
    rw [h.read_width a typed.1 w, h.read_width b typed.2 w, h.flags]
    exact (h.write_width _ _ _).pc _ _
  case bit w op d a =>
    have ha : tag e a = .data := by simpa [checkPure, pureEffect, scalarInputs] using checked
    simp only [afterPure, pureEffect, Lower.exec_bit, execBit]
    rw [h.read_width a ha w]
    exact (h.write_width _ _ _).pc _ _
  case vecMovi d imm dOnly =>
    exact (h.write_vector d _).pc _ _
  case vecDup d a index =>
    cases index with
    | none =>
      have ha : tag e a = .data := by simpa [checkPure, pureEffect, scalarInputs] using checked
      simp only [afterPure, pureEffect, Lower.exec_dup, execVecDup]
      rw [h.read_data a ha]
      exact (h.write_vector _ _).pc _ _
    | some index =>
      simp only [afterPure, pureEffect, Lower.exec_dup, execVecDup]
      rw [h.read_vector a]
      exact (h.write_vector _ _).pc _ _
  case vecTbl d a b =>
    simp only [afterPure, pureEffect, Lower.exec_tbl, execVecTbl]
    rw [h.read_vector a, h.read_vector b]
    exact (h.write_vector _ _).pc _ _
  case vecCompare op d a b =>
    simp only [afterPure, pureEffect, Lower.exec_compare, execVecCompare]
    have reads : ∀ r, s.readV r = t.readV r := h.read_vector
    simp only [reads]
    exact (h.write_vector _ _).pc _ _
  case vecLogical op d a b =>
    simp only [afterPure, pureEffect, Lower.exec_vecLogical, execVecLogical]
    rw [h.read_vector a, h.read_vector b]
    exact (h.write_vector _ _).pc _ _
  case vecShift left bits d a amount =>
    simp only [afterPure, pureEffect, Lower.exec_vecShift, execVecShift]
    rw [h.read_vector a]
    exact (h.write_vector _ _).pc _ _
  case vecShrn d a amount =>
    simp only [afterPure, pureEffect, Lower.exec_shrn, execVecShrn]
    rw [h.read_vector a]
    exact (h.write_vector _ _).pc _ _
  case vecReduce op d a =>
    change Related _ _ _ _ e {execVecReduce s op d a with pc := s.pc+4}
      {execVecReduce t op d a with pc := t.pc+4}
    unfold execVecReduce
    rw [h.read_vector a]
    exact (h.write_vector _ _).pc _ _
  case vecToGP w bits d a index =>
    simp only [afterPure, pureEffect, Lower.exec_toGP]
    rw [h.read_vector a]
    exact (h.write_width _ _ _).pc _ _
  case vecIns bits d a index =>
    have ha : tag e a = .data := by simpa [checkPure, pureEffect, scalarInputs] using checked
    change Related _ _ _ _ e
      {s.writeV d (insertLane bits (s.readV d) index ((s.readX a).setWidth bits)) with pc := s.pc+4}
      {t.writeV d (insertLane bits (t.readV d) index ((t.readX a).setWidth bits)) with pc := t.pc+4}
    rw [h.read_vector d, h.read_data a ha]
    exact (h.write_vector _ _).pc _ _
  case vecExt d a b offset =>
    simp only [afterPure, pureEffect, Lower.exec_vecExt]
    rw [h.read_vector a, h.read_vector b]
    exact (h.write_vector _ _).pc _ _

end Layout.AddressUse
