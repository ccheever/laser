import Layout.PoolGuard
import Layout.UseCertificate
import Layout.CheckedAddress
import Layout.ImageMemory
import Validator.Lower.FragmentV1.Operators

-- @ref LLP 0002.003#34-producers — [inferred] validate a finite range-flow annotation for the lexer's pool recipe rather than trusting its profile or input corpus.
namespace Layout.Bounds
open Validator Arm64
open AddressUse
set_option backward.isDefEq.respectTransparency false

inductive Phase where
  | entry | copy | constant | flags | condition | bounded | index | one | product | pointer | address
  deriving Repr, BEq, DecidableEq, ReflBEq, LawfulBEq, Inhabited

inductive Preserve where
  | copy | one | multiply | adr (off : Addr) | add
  deriving Repr, DecidableEq, Inhabited

def Preserve.instruction : Preserve → Instr
  | .copy => move 0 9
  | .one => .moveWide .x64 .movz 1 1 0
  | .multiply => .multiply .x64 false 0 0 1 31
  | .adr off => .adr false 1 off
  | .add => .addSub .x64 false false 0 1 (.shifted 0 .lsl 0)

def Facts (poolBase : Addr) : Phase → Arm64.State → Prop
  | .entry, _ => True
  | .copy, s => s.x 0 = s.x 9
  | .constant, s => s.x 0 = s.x 9 ∧ s.x 1 = 309
  | .flags, s => s.flags.c = decide (309 ≤ (s.x 9).toNat)
  | .condition, s => s.x 0 ≠ 0 → (s.x 9).toNat < 309
  | .bounded, s => (s.x 9).toNat < 309
  | .index, s | .product, s => (s.x 9).toNat < 309 ∧ s.x 0 = s.x 9
  | .one, s => (s.x 9).toNat < 309 ∧ s.x 0 = s.x 9 ∧ s.x 1 = 1
  | .pointer, s => (s.x 9).toNat < 309 ∧ s.x 0 = s.x 9 ∧ s.x 1 = poolBase
  | .address, s => (s.x 9).toNat < 309 ∧ s.x 0 = poolBase+s.x 9

theorem copy_value (s : Arm64.State) : exec (move 0 9) s =
    {s.writeX 0 (s.x 9) with pc := s.pc+4} := by
  simp [move, Lower.exec_logical, execLogical, operand, shift, State.read, State.write,
    State.readX, Width.bits, BitVec.shiftLeft_zero]

theorem preserve_index (p : Preserve) (s : Arm64.State) :
    (exec p.instruction s).x 9 = s.x 9 := by
  cases p
  case copy => rw [Preserve.instruction, copy_value]; simp [State.writeX]
  case one =>
    simp [Preserve.instruction, Lower.exec_wide, execMoveWide, State.write, State.writeX, Width.bits]
    intro impossible; change 9 = 1 at impossible; omega
  case multiply =>
    rw [Preserve.instruction, AddressUse.exec_multiply]
    simp [State.write, State.writeX, Width.bits]
  case adr off =>
    rw [Preserve.instruction, AddressUse.exec_adr]
    simp [State.writeX]
    intro impossible; change 9 = 1 at impossible; omega
  case add => rw [Preserve.instruction, exec_pool_add]; simp [State.writeX]

theorem cset_facts (s : Arm64.State) :
    (exec (.select .x64 .csinc 0 31 31 2) s).x 0 = (if s.flags.c then 0 else 1) ∧
    (exec (.select .x64 .csinc 0 31 31 2) s).x 9 = s.x 9 := by
  simp [State.read, State.readX, State.write, State.writeX, Width.bits]
  rfl

def checkTransfer (before after : Phase) (i : Instr) (fall : Bool) (hint : Preserve) (pc pool : Nat) : Bool :=
  match after with
  | .entry => true
  | .copy => before == .entry && decide (i = move 0 9)
  | .constant => before == .copy && decide (i = .moveWide .x64 .movz 1 309 0)
  | .flags => before == .constant && decide (i = .addSub .x64 true true 31 0 (.shifted 1 .lsl 0))
  | .condition => before == .flags && decide (i = .select .x64 .csinc 0 31 31 2)
  | .bounded =>
    if before == .bounded then decide (i = hint.instruction)
    else before == .condition && fall &&
      match i with
      | .compareBranch w nz rt off => decide (w = .x64) && (nz == false) && (rt == 0) && (off != 4)
      | _ => false

  | .index => before == .bounded && decide (i = move 0 9)
  | .one => before == .index && decide (i = .moveWide .x64 .movz 1 1 0)
  | .product => before == .one && decide (i = .multiply .x64 false 0 0 1 31)
  | .pointer => before == .product &&
    match i with
    | .adr page rd off => (page == false) && (rd == 1) && (target pc off == pool)
    | _ => false
  | .address => before == .pointer && decide (i = .addSub .x64 false false 0 1 (.shifted 0 .lsl 0))

theorem transfer_sound (before after : Phase) (i : Instr) (fall : Bool) (hint : Preserve)
    (pc pool : Nat) (checked : checkTransfer before after i fall hint pc pool = true)
    (base : Addr) (s : Arm64.State) (atPC : s.pc = base+BitVec.ofNat 64 pc)
    (facts : Facts (base+BitVec.ofNat 64 pool) before s)
    (atFall : fall = true → (exec i s).pc = s.pc+4) :
    Facts (base+BitVec.ofNat 64 pool) after (exec i s) := by
  cases after
  case entry => trivial
  case copy =>
    have parts : before = .entry ∧ i = move 0 9 := by simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    rw [copy_value]
    simp [Facts, State.writeX]
  case constant =>
    have parts : before = .copy ∧ i = .moveWide .x64 .movz 1 309 0 := by simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    have equation : exec (.moveWide .x64 .movz 1 309 0) s =
        {s.writeX 1 309 with pc := s.pc+4} := by
      simp [Lower.exec_wide, execMoveWide, State.write, Width.bits]
    rw [equation]
    exact ⟨facts,rfl⟩
  case flags =>
    have parts : before = .constant ∧ i = .addSub .x64 true true 31 0 (.shifted 1 .lsl 0) := by
      simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    obtain ⟨left,right⟩ := facts
    change (exec (Lower.FragmentV1.Recipe.comparison 0 1) s).flags.c = _
    rw [Lower.FragmentV1.Recipe.comparison_correct]
    change (addWithCarry (s.x 0) (~~~s.x 1) true).2.c = _
    rw [left,right,Lower.sub_carry]
    rfl
  case condition =>
    have parts : before = .flags ∧ i = .select .x64 .csinc 0 31 31 2 := by simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    change s.flags.c = decide (309 ≤ (s.x 9).toNat) at facts
    change (exec (.select .x64 .csinc 0 31 31 2) s).x 0 ≠ 0 →
      ((exec (.select .x64 .csinc 0 31 31 2) s).x 9).toNat < 309
    rw [(cset_facts s).1, (cset_facts s).2, facts]
    by_cases ge : 309 ≤ (s.x 9).toNat <;> simp [ge] <;> omega
  case bounded =>
    by_cases bounded : before = .bounded
    · subst before
      have eq : i = hint.instruction := by simpa [checkTransfer] using checked
      subst i
      change ((exec hint.instruction s).x 9).toNat < 309
      rw [preserve_index]
      exact facts
    · simp only [checkTransfer, beq_iff_eq, bounded, Bool.false_eq_true, ite_false,
        Bool.and_eq_true] at checked
      obtain ⟨⟨phase, falls⟩, checked⟩ := checked
      have phaseEq : before = .condition := by simpa using phase
      subst before
      cases i <;> simp [checkTransfer] at checked
      case compareBranch w nz rt off =>
        simp only [Bool.and_eq_true, decide_eq_true_eq, beq_iff_eq, bne_iff_ne, and_assoc] at checked
        obtain ⟨rfl,rfl,rfl,offNe⟩ := checked
        have fallsPC := atFall falls
        have nonzero : s.x 0 ≠ 0 := by
          intro zero
          simp [exec, State.read, State.readX, Width.bits, zero] at fallsPC
          exact offNe fallsPC
        exact facts nonzero

  case index =>
    have parts : before = .bounded ∧ i = move 0 9 := by simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    rw [copy_value]
    exact ⟨facts,rfl⟩
  case one =>
    have parts : before = .index ∧ i = .moveWide .x64 .movz 1 1 0 := by simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    have equation : exec (.moveWide .x64 .movz 1 1 0) s =
        {s.writeX 1 1 with pc := s.pc+4} := by
      simp [Lower.exec_wide, execMoveWide, State.write, Width.bits]
    rw [equation]
    exact ⟨facts.1,facts.2,rfl⟩
  case product =>
    have parts : before = .one ∧ i = .multiply .x64 false 0 0 1 31 := by simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    obtain ⟨bound, index, one⟩ := facts
    rw [AddressUse.exec_multiply]
    simp [Facts, State.read, State.readX, State.write, State.writeX, Width.bits, index, one, bound]
  case pointer =>
    simp only [checkTransfer, Bool.and_eq_true, beq_iff_eq] at checked
    obtain ⟨rfl, checked⟩ := checked
    cases i <;> simp at checked
    case adr page rd off =>
      simp only [Bool.and_eq_true, beq_iff_eq, and_assoc] at checked
      obtain ⟨rfl,rfl,targetEq⟩ := checked
      rw [AddressUse.exec_adr]
      have address : s.pc+off = base+BitVec.ofNat 64 pool := by
        rw [atPC, AddressUse.target_at_base, targetEq]
      exact ⟨facts.1,facts.2, address⟩
  case address =>
    have parts : before = .pointer ∧ i = .addSub .x64 false false 0 1 (.shifted 0 .lsl 0) := by
      simpa [checkTransfer] using checked
    obtain ⟨rfl,rfl⟩ := parts
    rw [exec_pool_add]
    obtain ⟨bound,index,pointer⟩ := facts
    simp [Facts, State.writeX, State.readX, bound, index, pointer]

structure Row where
  phase : Phase
  hint : Preserve := .copy
  deriving Repr, Inhabited

structure Certificate where
  templates : Array Row
  rows : Array Nat
  deriving Repr, Inhabited

def Certificate.row? (c : Certificate) (word : Nat) : Option Row :=
  c.rows[word]?.bind fun i => c.templates[i]?

def checkRow (old : Array (BitVec 32)) (layout : Layout.Certificate) (cert : Certificate)
    (returns : List Nat) (word : Nat) : Bool :=
  match cert.row? word, old[word]?.bind decode with
  | some row, some i =>
    (AddressUse.successors returns (4*word) i).all fun dst =>
      dst%4 == 0 && dst/4 < layout.oldCodeWords &&
      match cert.row? (dst/4) with
      | some next => checkTransfer row.phase next.phase i (dst == 4*(word+1)) row.hint (4*word) (4*layout.oldCodeWords)
      | none => false
  | _, _ => false

def check (old : Array (BitVec 32)) (layout : Layout.Certificate) (cert : Certificate) : Bool :=
  cert.rows.size == layout.oldCodeWords &&
  (match cert.row? layout.oldEntry with | some row => row.phase == .entry | none => false) &&
  (List.range layout.oldCodeWords).all (checkRow old layout cert (AddressUse.continuations old layout.oldCodeWords))

theorem check_edge (old : Array (BitVec 32)) (layout : Layout.Certificate) (cert : Certificate)
    (checked : check old layout cert = true) (word dst : Nat) (inside : word < layout.oldCodeWords)
    (row : Row) (i : Instr) (atRow : cert.row? word = some row) (decoded : old[word]?.bind decode = some i)
    (edge : dst ∈ AddressUse.successors (AddressUse.continuations old layout.oldCodeWords) (4*word) i) :
    ∃ next, cert.row? (dst/4) = some next ∧
      checkTransfer row.phase next.phase i (dst == 4*(word+1)) row.hint (4*word) (4*layout.oldCodeWords) = true := by
  simp only [check, Bool.and_eq_true] at checked
  have rowChecked := List.all_eq_true.mp checked.2 word (List.mem_range.mpr inside)
  simp only [checkRow,atRow,decoded] at rowChecked
  have checkedEdge := List.all_eq_true.mp rowChecked dst edge
  simp only [Bool.and_eq_true] at checkedEdge
  cases found : cert.row? (dst/4) with
  | none => simp [found] at checkedEdge
  | some next => exact ⟨next,rfl,by simpa [found] using checkedEdge.2⟩

structure Point where
  word : Nat
  machine : Arm64.State

/-- A trace step executes the actual decoded instruction and a checked CFG
edge. For RET, edge membership is the remaining saved-link provenance fact;
this definition does not infer it merely from a valid fetched PC. -/
structure Step (old : Array (BitVec 32)) (layout : Layout.Certificate) (base : Addr)
    (s t : Point) where
  inside : s.word < layout.oldCodeWords
  instruction : Instr
  decoded : old[s.word]?.bind decode = some instruction
  executed : t.machine = exec instruction s.machine
  oldPC : s.machine.pc = base+BitVec.ofNat 64 (4*s.word)
  newPC : t.machine.pc = base+BitVec.ofNat 64 (4*t.word)
  edge : 4*t.word ∈ AddressUse.successors (AddressUse.continuations old layout.oldCodeWords) (4*s.word) instruction

def At (cert : Certificate) (pool : Addr) (s : Point) : Prop :=
  ∃ row, cert.row? s.word = some row ∧ Facts pool row.phase s.machine

theorem step_actual (old : Array (BitVec 32)) (layout : Layout.Certificate) (base : Addr)
    (s t : Point) (step : Step old layout base s t)
    (placed : Showcase.FragmentV1.FragmentV1Machine.Placed old.toList base s.machine.mem) :
    Arm64.step s.machine = some t.machine := by
  have decoded := fetch_checked old base s.machine placed s.word _ step.oldPC step.decoded
  simp [Arm64.step, decoded, step.executed]

theorem step_facts (old : Array (BitVec 32)) (layout : Layout.Certificate) (cert : Certificate)
    (checked : check old layout cert = true) (base : Addr) (s t : Point)
    (step : Step old layout base s t) (facts : At cert (base+BitVec.ofNat 64 (4*layout.oldCodeWords)) s) :
    At cert (base+BitVec.ofNat 64 (4*layout.oldCodeWords)) t := by
  obtain ⟨row, atRow, facts⟩ := facts
  obtain ⟨next, atNext, accepted⟩ := check_edge old layout cert checked s.word (4*t.word)
    step.inside row step.instruction atRow step.decoded step.edge
  have atNext : cert.row? t.word = some next := by simpa using atNext
  refine ⟨next, atNext, ?_⟩
  rw [step.executed]
  apply transfer_sound row.phase next.phase step.instruction (4*t.word == 4*(s.word+1)) row.hint
    (4*s.word) (4*layout.oldCodeWords) accepted base s.machine step.oldPC facts
  intro fall
  have nextWord : t.word = s.word+1 := by have eq := beq_iff_eq.mp fall; omega
  rw [← step.executed, step.newPC, nextWord, step.oldPC]
  simp [Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

inductive Trace (old : Array (BitVec 32)) (layout : Layout.Certificate) (base : Addr) : Point → Point → Prop
  | refl (s) : Trace old layout base s s
  | next {s t u} : Trace old layout base s t → Step old layout base t u → Trace old layout base s u

theorem trace_facts (old : Array (BitVec 32)) (layout : Layout.Certificate) (cert : Certificate)
    (checked : check old layout cert = true) (base : Addr) (s t : Point)
    (trace : Trace old layout base s t) (facts : At cert (base+BitVec.ofNat 64 (4*layout.oldCodeWords)) s) :
    At cert (base+BitVec.ofNat 64 (4*layout.oldCodeWords)) t := by
  induction trace with
  | refl => exact facts
  | next previous step ih => exact step_facts old layout cert checked base _ _ step ih

theorem entry_facts (old : Array (BitVec 32)) (layout : Layout.Certificate) (cert : Certificate)
    (checked : check old layout cert = true) (pool : Addr) (s : Arm64.State) :
    At cert pool ⟨layout.oldEntry,s⟩ := by
  simp only [check, Bool.and_eq_true] at checked
  cases found : cert.row? layout.oldEntry with
  | none => simp [found] at checked
  | some row =>
    have entry : row.phase = .entry := by simpa [found] using checked.1.2
    exact ⟨row, found, by simp [entry,Facts]⟩

theorem address_guard (policy : MemoryPolicy) (resume : Addr → Addr → Prop)
    (s t : Arm64.State) (facts : Facts policy.oldPool .address s) (enough : 309 ≤ policy.poolBytes) :
    Guards policy resume (.memory true .b 0 0 (.offset 0)) (.memory true .b 0 0 (.offset 0)) .poolLoad s t := by
  obtain ⟨bound,address⟩ := facts
  refine ⟨(s.x 9).toNat, ?_, ?_⟩
  · change s.x 0+(0#64) = _
    rw [address]
    simp
  · change (s.x 9).toNat+1 ≤ policy.poolBytes
    omega

def checkDemands (old : Array (BitVec 32)) (layout : Layout.Certificate)
    (uses : UseCertificate) (cert : Certificate) : Bool :=
  (List.range layout.oldCodeWords).all fun word =>
    match uses.row? word, cert.row? word, old[word]?.bind decode with
    | some use, some row, some i =>
      match use.rule with
      | .poolLoad => row.phase == .address && decide (i = .memory true .b 0 0 (.offset 0))
      | _ => true
    | _, _, _ => false

theorem demanded_pool_guard (old : Array (BitVec 32)) (layout : Layout.Certificate)
    (uses : UseCertificate) (cert : Certificate) (checked : checkDemands old layout uses cert = true)
    (word : Nat) (inside : word < layout.oldCodeWords) (use : AddressUse.Row) (atUse : uses.row? word = some use)
    (isPool : use.rule = .poolLoad) (s t : Arm64.State) (policy : MemoryPolicy)
    (resume : Addr → Addr → Prop) (facts : At cert policy.oldPool ⟨word,s⟩) (enough : 309 ≤ policy.poolBytes) :
    ∃ i, old[word]?.bind decode = some i ∧ Guards policy resume i i .poolLoad s t := by
  obtain ⟨row, atRow, facts⟩ := facts
  simp only [checkDemands] at checked
  have accepted := List.all_eq_true.mp checked word (List.mem_range.mpr inside)
  simp only [atUse,atRow] at accepted
  cases decoded : old[word]?.bind decode with
  | none => simp [decoded] at accepted
  | some i =>
    simp only [decoded] at accepted
    rw [isPool] at accepted
    simp only [Bool.and_eq_true,beq_iff_eq,decide_eq_true_eq] at accepted
    obtain ⟨phase,rfl⟩ := accepted
    exact ⟨_,rfl,address_guard policy resume s t (phase ▸ facts) enough⟩

end Layout.Bounds
