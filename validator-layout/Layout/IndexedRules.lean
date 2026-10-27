import Layout.AddressRules
import Layout.PoolGuard

-- @ref LLP 0002.003#34-producers — [inferred] price the register-offset loads used by the route experiment separately from V2's immediate-offset certificate.
namespace Layout.AddressUse
open Validator Arm64

theorem indexed_offset (s : Arm64.State) (load : Bool) (size : Size) (rt rn rm : Reg)
    (ext : Extend) (amount : Nat) :
    exec (.memory load size rt rn (.reg rm ext amount)) s =
      exec (.memory load size rt rn (.offset (extend ext (s.readX rm) <<< amount))) s := by
  simp only [Lower.exec_memory, execMemory, address, writeback]

theorem indexed_data_load_sound {p : MemoryPolicy} {resume : Addr → Addr → Prop}
    {e : Env} {s t : Arm64.State} (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (size : Size) (rt rn rm : Reg) (ext : Extend) (amount : Nat)
    (baseData : tag e rn = .data) (indexData : tag e rm = .data)
    (inside : ∀ k, k < size.bytes → p.keep
      (s.readX rn true+(extend ext (s.readX rm) <<< amount)+BitVec.ofNat 64 k)) :
    Related resume p.oldPool p.newPool (p.Rel resume) (if size == .q then e else set e rt .data)
      (exec (.memory true size rt rn (.reg rm ext amount)) s)
      (exec (.memory true size rt rn (.reg rm ext amount)) t) := by
  rw [indexed_offset, indexed_offset, ← h.read_data rm indexData]
  exact data_load_sound h size rt rn _ baseData inside

theorem indexed_data_store_sound {p : MemoryPolicy} {resume : Addr → Addr → Prop}
    {e : Env} {s t : Arm64.State} (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (size : Size) (rt rn rm : Reg) (ext : Extend) (amount : Nat)
    (baseData : tag e rn = .data) (indexData : tag e rm = .data)
    (storedData : size ≠ .q → tag e rt = .data)
    (outside : p.StoreOutside (s.readX rn true+(extend ext (s.readX rm) <<< amount)) size.bytes) :
    Related resume p.oldPool p.newPool (p.Rel resume) e
      (exec (.memory false size rt rn (.reg rm ext amount)) s)
      (exec (.memory false size rt rn (.reg rm ext amount)) t) := by
  rw [indexed_offset, indexed_offset, ← h.read_data rm indexData]
  exact data_store_sound h size rt rn _ baseData storedData outside

theorem indexed_pool_load_sound {p : MemoryPolicy} {resume : Addr → Addr → Prop}
    {e : Env} {s t : Arm64.State} (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (size : Size) (rt rn rm : Reg) (ext : Extend) (amount : Nat)
    (valid : rn.toNat < 31) (basePool : tag e rn = .pool) (indexData : tag e rm = .data)
    (offset : Nat)
    (oldAddress : s.readX rn+(extend ext (s.readX rm) <<< amount) = p.oldPool+BitVec.ofNat 64 offset)
    (inside : offset+size.bytes ≤ p.poolBytes) :
    Related resume p.oldPool p.newPool (p.Rel resume) (if size == .q then e else set e rt .data)
      (exec (.memory true size rt rn (.reg rm ext amount)) s)
      (exec (.memory true size rt rn (.reg rm ext amount)) t) := by
  rw [indexed_offset, indexed_offset, ← h.read_data rm indexData]
  exact pool_load_sound h size rt rn valid _ basePool offset oldAddress inside

inductive IndexedRule where
  | load | store | poolLoad
  deriving Repr, DecidableEq

def checkIndexed (e : Env) (i j : Instr) (rule : IndexedRule) : Bool :=
  decide (i = j) && match i with
  | .memory load size rt rn (.reg rm _ _) =>
    (tag e rm == .data) && match rule with
    | .load => load && tag e rn == .data
    | .store => !load && tag e rn == .data && (decide (size = .q) || tag e rt == .data)
    | .poolLoad => load && rn.toNat < 31 && tag e rn == .pool
  | _ => false

def indexedGuards (p : MemoryPolicy) (i : Instr) (rule : IndexedRule) (s : Arm64.State) : Prop :=
  match i with
  | .memory _ size _ rn (.reg rm ext amount) =>
    let off := extend ext (s.readX rm) <<< amount
    match rule with
    | .load => ∀ k, k < size.bytes → p.keep (s.readX rn true+off+BitVec.ofNat 64 k)
    | .store => p.StoreOutside (s.readX rn true+off) size.bytes
    | .poolLoad => ∃ offset : Nat, s.readX rn+off = p.oldPool+BitVec.ofNat 64 offset ∧ offset+size.bytes ≤ p.poolBytes
  | _ => False

def afterIndexed (e : Env) (i : Instr) (rule : IndexedRule) : Env :=
  match rule, i with
  | .store, _ => e
  | _, .memory _ size rt .. => if size == .q then e else set e rt .data
  | _, _ => e

theorem indexed_rule_sound (e : Env) (i j : Instr) (rule : IndexedRule)
    (checked : checkIndexed e i j rule = true)
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (s t : Arm64.State)
    (related : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (guards : indexedGuards p i rule s) :
    Related resume p.oldPool p.newPool (p.Rel resume) (afterIndexed e i rule) (exec i s) (exec j t) := by
  simp only [checkIndexed, Bool.and_eq_true, decide_eq_true_eq] at checked
  obtain ⟨rfl, checked⟩ := checked
  split at checked <;> simp only [Bool.false_eq_true, Bool.and_eq_true, beq_iff_eq] at checked
  rename_i load size rt rn rm ext amount
  obtain ⟨index, checked⟩ := checked
  cases rule <;> simp only [Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq] at checked
  case load =>
    obtain ⟨rfl,base⟩ := checked
    exact indexed_data_load_sound related _ _ _ _ _ _ base index guards
  case store =>
    simp only [Bool.not_eq_true', Bool.or_eq_true, decide_eq_true_eq] at checked
    obtain ⟨⟨rfl,base⟩,stored⟩ := checked
    apply indexed_data_store_sound related _ _ _ _ _ _ base index ?_ guards
    intro notVector
    rcases stored with vector | scalar
    · exact False.elim (notVector vector)
    · exact beq_iff_eq.mp scalar
  case poolLoad =>
    obtain ⟨⟨rfl,valid⟩,base⟩ := checked
    obtain ⟨offset,address,inside⟩ := guards
    exact indexed_pool_load_sound related _ _ _ _ _ _ valid base index offset address inside

/-- The route experiment's CMP-immediate / B.HS rejects the bad index before
its ADR/indexed byte load. This does not need an unrestricted range solver. -/
theorem direct_unsigned_bound (s : Arm64.State) (rn : Reg) (valid : rn.toNat < 31) (off : Addr) (notNext : off ≠ 4)
    (fall : (exec (.branchCond 2 off)
      (exec (.addSub .x64 true true 31 rn (.imm 309)) s)).pc = s.pc+8) :
    (s.readX rn).toNat < 309 := by
  have comparison : exec (.addSub .x64 true true 31 rn (.imm 309)) s =
      {s with flags := (addWithCarry (s.readX rn) (~~~(309#64)) true).2, pc := s.pc+4} := by
    simp [Lower.exec_add, execAdd, operand, State.read, State.readX, State.write, State.writeX, Width.bits, valid]
  rw [comparison] at fall
  have carry := Lower.sub_carry (s.readX rn) (309#64)
  by_cases bound : (s.readX rn).toNat < 309
  · exact bound
  have ge : 309 ≤ (s.readX rn).toNat := by omega
  have geBV : (309#64) ≤ s.readX rn := ge
  have flagsTrue : (addWithCarry (s.readX rn) (~~~(309#64)) true).2.c = true := by
    rw [carry]
    simp [geBV]
  change (if (addWithCarry (s.readX rn) (~~~(309#64)) true).2.c then (s.pc+4)+off else (s.pc+4)+4) = s.pc+8 at fall
  rw [flagsTrue] at fall
  change (s.pc+4)+off = s.pc+8 at fall
  have eq : off = 4 := by
    have eq : (s.pc+4)+off = (s.pc+4)+4 := by simpa [BitVec.add_assoc] using fall
    exact (BitVec.add_right_inj _).mp eq
  exact False.elim (notNext eq)

theorem indexed_byte_pool_guard (p : MemoryPolicy) (s : Arm64.State) (rt rn rm : Reg)
    (pointer : s.readX rn = p.oldPool) (bound : (s.readX rm).toNat < 309) (enough : 309 ≤ p.poolBytes) :
    indexedGuards p (.memory true .b rt rn (.reg rm .uxtx 0)) .poolLoad s := by
  refine ⟨(s.readX rm).toNat, ?_, ?_⟩
  · simp [extend, pointer]
  · change (s.readX rm).toNat+1 ≤ p.poolBytes
    omega

end Layout.AddressUse
