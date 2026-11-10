import Lz4W.Machine.Access

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [inferred] Tie the hand-written dynamic footprint to executable semantics.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact dynamic loads and stores.
-/
namespace Lz4W.Machine
open Validator Arm64
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
-- [inferred] Constructor cases intentionally share a simplification list.
set_option linter.unusedSimpArgs false

/-- [inferred] Architectural observations, excluding memory itself. -/
def ControlView (s : State) := (s.x, s.sp, s.pc, s.flags, s.v)

/-- [inferred] Agreement includes every byte of each declared access. -/
def AccessAgreement (i : Instr) (s : State) (m : Mem) : Prop :=
  ∀ e ∈ accesses i s, ∀ j, j < e.bytes → m (ptr e.addr j) = s.mem (ptr e.addr j)

theorem accesses_stores (i : Instr) (s : State) :
    ((accesses i s).filter (fun e => !e.load)).map (fun e => (e.addr, e.bytes)) =
      Conformance.stores i s := by
  cases i <;> try rfl
  case memory load size rt rn mode => cases load <;> rfl
  case pair load w rt rt2 rn mode => cases load <;> rfl

theorem access_readLE {i : Instr} {s : State} {m : Mem}
    (h : AccessAgreement i s m) (e : Access) (he : e ∈ accesses i s) :
    m.readLE e.addr e.bytes = s.mem.readLE e.addr e.bytes :=
  Lower.readLE_congr m s.mem e.addr e.bytes (h e he)

@[simp] theorem address_mem (s : State) (m : Mem) (r : Reg) (mode : Address) :
    address {s with mem := m} r mode = address s r mode := by
  cases mode <;> rfl

@[simp] theorem readX_mem (s : State) (m : Mem) (r : Reg) (sp : Bool) :
    ({s with mem := m}).readX r sp = s.readX r sp := rfl

@[simp] theorem read_mem (s : State) (m : Mem) (w : Width) (r : Reg) (sp : Bool) :
    ({s with mem := m}).read w r sp = s.read w r sp := rfl

@[simp] theorem readV_mem (s : State) (m : Mem) (r : Reg) :
    ({s with mem := m}).readV r = s.readV r := rfl

@[simp] theorem operand_mem (s : State) (m : Mem) (w : Width) (rhs : Operand) :
    operand {s with mem := m} w rhs = operand s w rhs := by
  cases rhs <;> rfl

/-- [observed] The image has no pair transfers or PC-relative literal loads. -/
def FootprintForm : Instr → Prop
  | .pair .. | .literal .. => False
  | _ => True

instance (i : Instr) : Decidable (FootprintForm i) := by
  cases i <;> unfold FootprintForm <;> infer_instance

theorem image_footprint_form :
    Image.instructions.all (fun i => decide (FootprintForm i)) = true := by
  rw [← Image.table_eq]
  decide

@[simp] theorem size_q_iff (size : Size) : (size == Size.q) = true ↔ size = Size.q := by
  cases size <;> decide

theorem exec_access_congr (i : Instr) (s : State) (m : Mem)
    (hi : i ∈ Image.instructions) (h : AccessAgreement i s m) :
    ControlView (exec i {s with mem := m}) = ControlView (exec i s) := by
  have hf := of_decide_eq_true (List.all_eq_true.mp image_footprint_form i hi)
  cases i <;> try rfl
  case' addSub w sub f d n rhs =>
    change ControlView {execAdd {s with mem := m} w sub f d n rhs with pc := s.pc+4} =
      ControlView {execAdd s w sub f d n rhs with pc := s.pc+4}
    cases f <;> cases rhs <;> by_cases hd : d.toNat < 31
    all_goals
      simp only [ControlView, execAdd, State.write, State.writeX, hd,
        read_mem, operand_mem, Bool.false_eq_true, ite_false, ite_true,
        Bool.not_true, Bool.not_false, Bool.true_and, Bool.and_true]
      rfl
  case' logical w op inv d n rhs =>
    change ControlView {execLogical {s with mem := m} w op inv d n rhs with pc := s.pc+4} =
      ControlView {execLogical s w op inv d n rhs with pc := s.pc+4}
    cases op <;> cases rhs <;> cases inv <;> by_cases hd : d.toNat < 31
    all_goals
      simp only [ControlView, execLogical, State.write, State.writeX, hd,
        read_mem, operand_mem, Bool.false_eq_true, ite_false, ite_true,
        Bool.not_true, Bool.not_false, Bool.true_and, Bool.and_true]
      rfl
  case' moveWide w op d imm amt =>
    change ControlView {execMoveWide {s with mem := m} w op d imm amt with pc := s.pc+4} =
      ControlView {execMoveWide s w op d imm amt with pc := s.pc+4}
  case' bitfield w sg d n r t =>
    change ControlView {execBitfield {s with mem := m} w sg d n r t with pc := s.pc+4} =
      ControlView {execBitfield s w sg d n r t with pc := s.pc+4}
  case' shiftVar w op d n rm =>
    change ControlView {({s with mem := m}).write w d (shift op (s.read w n) ((s.read w rm) &&& BitVec.ofNat w.bits (w.bits-1)).toNat) with pc := s.pc+4} =
      ControlView {(s).write w d (shift op (s.read w n) ((s.read w rm) &&& BitVec.ofNat w.bits (w.bits-1)).toNat) with pc := s.pc+4}
  case' multiply w sub d n rm a =>
    change ControlView {({s with mem := m}).write w d (if sub then s.read w a - s.read w n * s.read w rm else s.read w a + s.read w n * s.read w rm) with pc := s.pc+4} =
      ControlView {(s).write w d (if sub then s.read w a - s.read w n * s.read w rm else s.read w a + s.read w n * s.read w rm) with pc := s.pc+4}
  case' adr page d off =>
    change ControlView {({s with mem := m}).writeX d ((if page then s.pc &&& ~~~(4095#64) else s.pc) + off) with pc := s.pc+4} =
      ControlView {(s).writeX d ((if page then s.pc &&& ~~~(4095#64) else s.pc) + off) with pc := s.pc+4}
  case' select w op d n rm cond =>
    let result := fun (t : State) =>
      let b := t.read w rm
      let other := match op with
        | .csel => b | .csinc => b + 1 | .csinv => ~~~b | .csneg => -b
      t.write w d (if condition t.flags cond then t.read w n else other)
    cases op <;> change ControlView {result {s with mem := m} with pc := s.pc+4} =
      ControlView {result s with pc := s.pc+4}
    all_goals dsimp only [result]
  case' bit w op d n =>
    change ControlView {execBit {s with mem := m} w op d n with pc := s.pc+4} =
      ControlView {execBit s w op d n with pc := s.pc+4}
  case' memory load size d n mode =>
    change ControlView {execMemory {s with mem := m} load size d n mode with pc := s.pc+4} =
      ControlView {execMemory s load size d n mode with pc := s.pc+4}
    have hr := access_readLE h ⟨load, (address s n mode).1, size.bytes⟩ (by simp [accesses])
    cases size
  case pair => exact False.elim hf
  case literal => exact False.elim hf
  case' vecToGP w bits d n idx =>
    change ControlView {({s with mem := m}).write w d ((lane bits (s.readV n) idx).setWidth w.bits) with pc := s.pc+4} =
      ControlView {(s).write w d ((lane bits (s.readV n) idx).setWidth w.bits) with pc := s.pc+4}
  case' branch link off => cases link <;> rfl
  all_goals
    simp_all only [ControlView, State.write, State.writeX, State.writeV,
      writeback, execMoveWide, execBitfield, execBit, execLiteral,
      execMemory, ptr, Size.bytes, read_mem, readX_mem, readV_mem,
      operand_mem, address_mem, Bool.false_eq_true, ite_false, ite_true, size_q_iff, reduceCtorEq]
  all_goals repeat' first | rfl | (split <;> try simp_all only [ite_true, ite_false, size_q_iff, reduceCtorEq])

end Lz4W.Machine
