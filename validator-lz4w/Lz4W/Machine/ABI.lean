import Lz4W.Machine.Fetch
import Lz4W.Machine.Memory

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [inferred] Execution preserves the ABI by its write destinations.
NoForbidden controls reads too; it is a separate part of the image certificate.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — preserve SP, x18–x30 and all of v8–v15.
-/
namespace Lz4W.Machine
open Validator Arm64
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem abi_refl (s : State) : ABIFrame s s :=
  ⟨rfl, fun _ _ => rfl, fun _ _ _ => rfl⟩

theorem abi_trans {s t u : State} (h : ABIFrame s t) (g : ABIFrame t u) : ABIFrame s u :=
  ⟨g.1.trans h.1, fun r hr => (g.2.1 r hr).trans (h.2.1 r hr),
    fun r hr hl => (g.2.2 r hr hl).trans (h.2.2 r hr hl)⟩

@[simp] theorem abi_pc (s t : State) (p : Addr) :
    ABIFrame s {t with pc := p} ↔ ABIFrame s t := Iff.rfl
@[simp] theorem abi_flags (s t : State) (f : Flags) :
    ABIFrame s {t with flags := f} ↔ ABIFrame s t := Iff.rfl
@[simp] theorem abi_mem (s t : State) (m : Mem) :
    ABIFrame s {t with mem := m} ↔ ABIFrame s t := Iff.rfl

def XWriteSafe (d : Reg) (sp : Bool) : Prop :=
  d.toNat < 18 ∨ d.toNat = 31 ∧ sp = false

def VWriteSafe (d : Reg) : Prop := d.toNat < 8 ∨ 16 ≤ d.toNat

def WritebackSafe (rn : Reg) : Address → Prop
  | .pre _ | .post _ => XWriteSafe rn true
  | _ => True

instance (d : Reg) (sp : Bool) : Decidable (XWriteSafe d sp) := by
  unfold XWriteSafe; infer_instance
instance (d : Reg) : Decidable (VWriteSafe d) := by
  unfold VWriteSafe; infer_instance
instance (rn : Reg) (mode : Address) : Decidable (WritebackSafe rn mode) := by
  cases mode <;> unfold WritebackSafe <;> infer_instance

/-- [inferred] Only write effects matter here; operands and flag arithmetic are arbitrary. -/
def FormABI : Instr → Prop
  | .addSub _ _ f d _ rhs =>
    XWriteSafe d ((match rhs with | .shifted .. => false | _ => true) && !f)
  | .logical _ op _ d _ rhs =>
    XWriteSafe d (match rhs with | .imm _ => op != .ands | _ => false)
  | .moveWide _ _ d .. | .bitfield _ _ d .. | .shiftVar _ _ d ..
  | .multiply _ _ d .. | .adr _ d .. | .select _ _ d .. | .bit _ _ d ..
  | .vecToGP _ _ d .. => XWriteSafe d false
  | .branch link _ => link = false
  | .memory load size d rn mode =>
    WritebackSafe rn mode ∧ (if load then if size = .q then VWriteSafe d else XWriteSafe d false else True)
  | .pair load _ d e rn mode =>
    WritebackSafe rn mode ∧ (if load then XWriteSafe d false ∧ XWriteSafe e false else True)
  | .literal vec d _ => if vec then VWriteSafe d else XWriteSafe d false
  | .vecMovi d .. | .vecDup d .. | .vecTbl d .. | .vecCompare _ d ..
  | .vecLogical _ d .. | .vecShift _ _ d .. | .vecShrn d ..
  | .vecReduce _ d .. | .vecIns _ d .. | .vecExt d .. => VWriteSafe d
  | _ => True

instance (i : Instr) : Decidable (FormABI i) := by
  unfold FormABI
  split <;> infer_instance

theorem abi_writeX (s : State) (d : Reg) (v : Addr) (sp : Bool) (h : XWriteSafe d sp) :
    ABIFrame s (s.writeX d v sp) := by
  rcases h with hd | ⟨hd, rfl⟩
  · have hlt : d.toNat < 31 := by omega
    simp [ABIFrame, State.writeX, hlt]
    intro r hr
    have : r.val ≠ d.toNat := by omega
    simp [this]
  · simp [ABIFrame, State.writeX, hd]

theorem abi_write (s : State) (w : Width) (d : Reg) (v : BitVec w.bits) (sp : Bool)
    (h : XWriteSafe d sp) : ABIFrame s (s.write w d v sp) := abi_writeX s d _ sp h

theorem abi_writeV (s : State) (d : Reg) (v : BitVec 128) (h : VWriteSafe d) :
    ABIFrame s (s.writeV d v) := by
  simp [ABIFrame, State.writeV]
  intro r hr hl
  have : r.val ≠ d.toNat := by unfold VWriteSafe at h; omega
  simp [this]

theorem abi_writeback (s t : State) (rn : Reg) (mode : Address)
    (h : WritebackSafe rn mode) : ABIFrame t (writeback t rn (address s rn mode).2) := by
  cases mode with
  | offset off => exact abi_refl _
  | reg rm ext amount => exact abi_refl _
  | pre off => exact abi_writeX _ _ _ _ h
  | post off => exact abi_writeX _ _ _ _ h

theorem exec_abi (i : Instr) (s : State) (h : FormABI i) : ABIFrame s (exec i s) := by
  cases i with
  | addSub w sub f d rn rhs =>
    simp only [FormABI] at h
    change ABIFrame s {execAdd s w sub f d rn rhs with pc := s.pc+4}
    simp only [abi_pc, execAdd]
    split <;> exact abi_write _ _ _ _ _ h
  | logical w op inv d rn rhs =>
    simp only [FormABI] at h
    change ABIFrame s {execLogical s w op inv d rn rhs with pc := s.pc+4}
    simp only [abi_pc, execLogical]
    split <;> exact abi_write _ _ _ _ _ h
  | memory load size d rn mode =>
    change WritebackSafe rn mode ∧ _ at h
    simp only [exec_memory_eq, abi_pc, execMemory]
    apply abi_trans (g := abi_writeback s _ rn mode h.1)
    cases load
    · simp only [Bool.false_eq_true, ite_false, abi_mem]
      exact abi_refl _
    · simp only [ite_true]
      cases size <;> simp only [↓reduceIte] at h
      all_goals first
        | exact abi_writeX _ _ _ _ h.2
        | exact abi_writeV _ _ _ h.2
  | pair load w d e rn mode =>
    change WritebackSafe rn mode ∧ _ at h
    simp only [exec_pair_eq, abi_pc, execPair]
    apply abi_trans (g := abi_writeback s _ rn mode h.1)
    cases load
    · simp only [Bool.false_eq_true, ite_false, abi_mem]
      exact abi_refl _
    · simp only [ite_true]
      exact abi_trans (abi_writeX _ _ _ _ h.2.1) (abi_writeX _ _ _ _ h.2.2)
  | branch link off =>
    have hl : link = false := h
    subst link
    exact abi_refl s
  | literal vec d off =>
    change ABIFrame s {execLiteral s vec d off with pc := s.pc+4}
    cases vec <;> simp only [FormABI, execLiteral, Bool.false_eq_true, ite_false, ite_true, abi_pc] at *
    · exact abi_writeX _ _ _ _ h
    · exact abi_writeV _ _ _ h
  | moveWide w op d imm amount => exact abi_write _ _ _ _ _ h
  | bitfield w signed d rn r t => exact abi_write _ _ _ _ _ h
  | shiftVar w op d rn rm => exact abi_write _ _ _ _ _ h
  | multiply w sub d rn rm ra => exact abi_write _ _ _ _ _ h
  | adr page d off => exact abi_writeX _ _ _ _ h
  | select w op d rn rm cond => exact abi_write _ _ _ _ _ h
  | bit w op d rn => exact abi_write _ _ _ _ _ h
  | vecToGP w bits d rn idx => exact abi_write _ _ _ _ _ h
  | branchCond cond off => exact abi_refl s
  | compareBranch w nz r off => exact abi_refl s
  | testBranch nz r bit off => exact abi_refl s
  | branchReg rn ret => exact abi_refl s
  | condCompare w sub rn rhs cond nzcv => exact abi_refl s
  | vecMovi d imm dOnly =>
    change ABIFrame s {execVecMovi s d imm dOnly with pc := s.pc+4}
    simp only [abi_pc, execVecMovi]
    exact abi_writeV _ _ _ h
  | vecDup d rn idx =>
    change ABIFrame s {execVecDup s d rn idx with pc := s.pc+4}
    simp only [abi_pc, execVecDup]
    exact abi_writeV _ _ _ h
  | vecTbl d table idx =>
    change ABIFrame s {execVecTbl s d table idx with pc := s.pc+4}
    simp only [abi_pc, execVecTbl]
    exact abi_writeV _ _ _ h
  | vecCompare op d rn rm =>
    change ABIFrame s {execVecCompare s op d rn rm with pc := s.pc+4}
    simp only [abi_pc, execVecCompare]
    exact abi_writeV _ _ _ h
  | vecLogical op d rn rm =>
    change ABIFrame s {execVecLogical s op d rn rm with pc := s.pc+4}
    simp only [abi_pc, execVecLogical]
    exact abi_writeV _ _ _ h
  | vecShift left bits d rn amount =>
    change ABIFrame s {execVecShift s left bits d rn amount with pc := s.pc+4}
    simp only [abi_pc, execVecShift]
    exact abi_writeV _ _ _ h
  | vecShrn d rn amount =>
    change ABIFrame s {execVecShrn s d rn amount with pc := s.pc+4}
    simp only [abi_pc, execVecShrn]
    exact abi_writeV _ _ _ h
  | vecReduce op d rn =>
    change ABIFrame s {execVecReduce s op d rn with pc := s.pc+4}
    simp only [abi_pc, execVecReduce]
    exact abi_writeV _ _ _ h
  | vecIns bits d rn idx =>
    change ABIFrame s (s.writeV d (insertLane bits (s.readV d) idx ((s.readX rn).setWidth bits)))
    exact abi_writeV _ _ _ h
  | vecExt d rn rm off =>
    change ABIFrame s (s.writeV d (((s.readV rm ++ s.readV rn) >>> (8*off)).setWidth 128))
    exact abi_writeV _ _ _ h

theorem image_formABI : Image.instructions.all (fun i => decide (FormABI i)) = true := by
  rw [← Image.table_eq]
  decide

theorem image_abi {j : Nat} {i : Instr} (hi : Image.instructions[j]? = some i) (s : State) :
    ABIFrame s (exec i s) := by
  apply exec_abi
  exact of_decide_eq_true (List.all_eq_true.mp image_formABI i (List.mem_of_getElem? hi))

theorem image_abi_noForbidden {j : Nat} {i : Instr} (hi : Image.instructions[j]? = some i) (s : State) :
    ABIFrame s (exec i s) ∧ NoForbidden i := ⟨image_abi hi s, (image_static_at hi).1⟩

end Lz4W.Machine
