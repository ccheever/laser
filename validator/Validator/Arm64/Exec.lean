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

namespace Conformance

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] prove the frame for all addresses, rather than sampling an enormous sparse code mapping.
def stores (i : Instr) (s : State) : List (Addr × Nat) :=
  match i with
  | .memory false size _ rn mode => [(address s rn mode |>.1, size.bytes)]
  | .pair false w _ _ rn mode =>
    let a := (address s rn mode).1
    [(a, w.bits/8), (a + BitVec.ofNat 64 (w.bits/8), w.bits/8)]
  | _ => []

private theorem write_frame (m : Mem) (a x : Addr) (n : Nat) (v : BitVec (8*n))
    (outside : ∀ k, k < n → x ≠ a + BitVec.ofNat 64 k) :
    (m.writeLE a n v) x = m x := by
  induction n generalizing m a with
  | zero => rfl
  | succ n ih =>
    rw [Mem.writeLE, ih]
    · have h0 : x ≠ a := by simpa using outside 0 (by omega)
      simp [h0]
    · intro k hk
      simpa [Nat.add_comm k 1, BitVec.ofNat_add, BitVec.add_assoc] using outside (k+1) (by omega)

private theorem writeX_mem (s : State) (r : Reg) (v : BitVec 64) (sp : Bool) :
    (s.writeX r v sp).mem = s.mem := by unfold State.writeX; split <;> first | rfl | (split <;> rfl)

attribute [local simp] writeX_mem

private theorem writeback_mem (s : State) (rn : Reg) (wb : Option (BitVec 64)) :
    (writeback s rn wb).mem = s.mem := by
  cases wb <;> simp [writeback]

/-- [observed] Kernel-checked frame for the actual executable semantics, including all code and scratch margins. -/
theorem exec_frame (i : Instr) (s : State) (x : Addr)
    (outside : ∀ a n, (a,n) ∈ stores i s → ∀ k, k < n → x ≠ a + BitVec.ofNat 64 k) :
    (exec i s).mem x = s.mem x := by
  cases i
  case memory load size rt rn mode =>
    cases load
    · simp only [exec, execData, execMemory, Bool.false_eq_true, ite_false, writeback_mem]
      apply write_frame
      intro k hk
      exact outside _ _ (by simp [stores]) k hk
    · simp only [exec, execData, execMemory, ite_true, writeback_mem]
      split <;> simp [State.writeV]
  case pair load w rt rt2 rn mode =>
    cases load
    · simp only [exec, execData, execPair, Bool.false_eq_true, ite_false, writeback_mem]
      rw [write_frame]
      · apply write_frame
        intro k hk
        exact outside _ _ (by simp [stores]) k hk
      · intro k hk
        exact outside _ _ (by simp [stores]) k hk
    · simp [exec, execData, execPair, writeback_mem]
  all_goals
    simp [exec, execData, State.write, State.writeV,
      execAdd, execLogical, execMoveWide, execBitfield, execBit, execLiteral,
      execVecMovi, execVecDup, execVecTbl, execVecCompare, execVecLogical,
      execVecShift, execVecShrn, execVecReduce]
  all_goals split <;> simp_all

def writesInScratch (i : Instr) (s : State) (scratch : Addr) : Bool :=
  (stores i s).all fun (a,n) => (List.range n).all fun k =>
    (a + BitVec.ofNat 64 k - scratch).toNat < 2048

/-- [observed] The checker's finite footprint test implies equality at EVERY address outside scratch. -/
theorem frame_checked (i : Instr) (s : State) (scratch x : Addr)
    (checked : writesInScratch i s scratch = true)
    (outside : ¬ (x-scratch).toNat < 2048) : (exec i s).mem x = s.mem x := by
  apply exec_frame
  intro a n member k hk eq
  have h := List.all_eq_true.mp checked (a,n) member
  have h := List.all_eq_true.mp h k (List.mem_range.mpr hk)
  subst x
  exact outside (of_decide_eq_true h)

end Conformance

end Validator.Arm64
