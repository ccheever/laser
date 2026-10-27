import Layout.AddressRules

-- @ref LLP 0002.003#34-producers — [inferred] finite address-use annotations are untrusted; instruction forms and register types are checked.
namespace Layout.AddressUse
open Validator Arm64
set_option maxRecDepth 4096
set_option maxHeartbeats 800000

inductive Rule where
  | pure | save | restore | load | store | poolAdr | poolAdd | poolLoad | jump | call | ret | condition | literal
  deriving Repr, BEq, DecidableEq, ReflBEq, LawfulBEq, Inhabited

structure Row where
  before : Array Kind
  rule : Rule
  deriving Repr, Inhabited

structure UseCertificate where
  /-- Fixed offsets from x6, each reserving eight private bytes. -/
  slots : Array Addr
  /-- Repeated environments/rules share a finite template; large constructor
  arrays otherwise dominate elaboration before the checker starts. -/
  templates : Array Row
  /-- One untrusted template index per old code word. -/
  rows : Array Nat
  deriving Repr, Inhabited

def Row.env (row : Row) : Env := fun r => row.before[r.val]?.getD .dead

def UseCertificate.row? (uses : UseCertificate) (word : Nat) : Option Row :=
  uses.rows[word]?.bind fun index => uses.templates[index]?

def sameEnv (a b : Env) : Bool :=
  (List.finRange 31).all fun r => a r == b r

theorem sameEnv_sound (a b : Env) (checked : sameEnv a b = true) : a = b := by
  funext r
  exact beq_iff_eq.mp (List.all_eq_true.mp checked r (by simp))

def checkRule (slots : Array Addr) (e : Env) (i j : Instr) (rule : Rule) : Bool :=
  match rule with
  | .pure => decide (i = j) && checkPure e i
  | .save => match i with
    | .memory load size rt rn (.offset off) =>
      (load == false) && decide (size = .x) && (rt == 30) && (rn == 6) &&
      decide (i = j) && slots.contains off && (tag e 6 == .data) && (tag e 30 == .link)
    | _ => false
  | .restore => match i with
    | .memory load size rt rn (.offset off) =>
      (load == true) && decide (size = .x) && (rt == 30) && (rn == 6) &&
      decide (i = j) && slots.contains off && (tag e 6 == .data)
    | _ => false
  | .load => match i with
    | .memory load _ _ rn (.offset _) => (load == true) && decide (i = j) && (tag e rn == .data)
    | _ => false
  | .store => match i with
    | .memory load size rt rn (.offset _) =>
      (load == false) && decide (i = j) && (tag e rn == .data) &&
      (decide (size = .q) || (tag e rt == .data))
    | _ => false
  | .poolAdr => match i, j with
    | .adr page rd _, .adr page' rd' _ =>
      (page == false) && (page' == false) && (rd == rd') && rd.toNat < 31
    | _, _ => false
  | .poolAdd => match i with
    | .addSub w sub flags rd rn (.shifted rm shift amount) =>
      decide (w = .x64) && (sub == false) && (flags == false) && decide (shift = .lsl) &&
      (amount == 0) && decide (i = j) && rd.toNat < 31 && rn.toNat < 31 &&
      (tag e rn == .pool) && (tag e rm == .data)
    | _ => false
  | .poolLoad => match i with
    | .memory load _ _ rn (.offset _) =>
      (load == true) && decide (i = j) && rn.toNat < 31 && (tag e rn == .pool)
    | _ => false
  | .jump => match i, j with
    | .branch link _, .branch link' _ => (link == false) && (link' == false)
    | _, _ => false
  | .call => match i, j with
    | .branch link _, .branch link' _ => (link == true) && (link' == true)
    | _, _ => false
  | .ret => match i, j with
    | .branchReg rn ret, .branchReg rn' ret' =>
      (rn == 30) && (rn' == 30) && (ret == true) && (ret' == true) && (tag e 30 == .link)
    | _, _ => false
  | .condition => match i, j with
    | .branchCond .., .branchCond .. => true
    | .compareBranch w _ rt _, .compareBranch w' _ rt' _ =>
      decide (w = w') && (rt == rt') && (tag e rt == .data)
    | .testBranch _ rt bit _, .testBranch _ rt' bit' _ =>
      (rt == rt') && (bit == bit') && (tag e rt == .data)
    | _, _ => false
  | .literal => match i, j with
    | .literal vector rt _, .literal vector' rt' _ => (vector == vector') && (rt == rt')
    | _, _ => false

def afterRule (e : Env) (i : Instr) (rule : Rule) : Env :=
  match rule, i with
  | .pure, _ => afterPure e i
  | .restore, _ | .call, _ => set e 30 .link
  | .load, .memory _ size rt .. | .poolLoad, .memory _ size rt .. =>
    if size == .q then e else set e rt .data
  | .poolAdr, .adr _ rd _ | .poolAdd, .addSub _ _ _ rd .. => set e rd .pool
  | .literal, .literal vector rt _ => if vector then e else set e rt .data
  | _, _ => e

/-- These are explicit remaining semantic guards, not fields of the finite
certificate. In particular, accepting a scalar-based load/store does not prove
that its address avoids a private link cell. -/
def Guards (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (i j : Instr) (rule : Rule) (s t : Arm64.State) : Prop :=
  match rule, i, j with
  | .save, .memory _ _ _ _ (.offset off), _
  | .restore, .memory _ _ _ _ (.offset off), _ => s.readX 6+off ∈ p.slots
  | .load, .memory _ size _ rn (.offset off), _ =>
    ∀ k, k < size.bytes → p.keep (s.readX rn true+off+BitVec.ofNat 64 k)
  | .store, .memory _ size _ rn (.offset off), _ => p.StoreOutside (s.readX rn true+off) size.bytes
  | .poolAdr, .adr _ _ off, .adr _ _ off' =>
    value resume p.oldPool p.newPool .pool (s.pc+off) (t.pc+off')
  | .poolLoad, .memory _ size _ rn (.offset off), _ =>
    ∃ offset : Nat, s.readX rn+off = p.oldPool+BitVec.ofNat 64 offset ∧ offset+size.bytes ≤ p.poolBytes
  | .call, _, _ => resume (s.pc+4) (t.pc+4)
  | .literal, .literal vector _ off, .literal _ _ off' =>
    ∃ offset : Nat, s.pc+off = p.oldPool+BitVec.ofNat 64 offset ∧
      t.pc+off' = p.newPool+BitVec.ofNat 64 offset ∧
      offset+(if vector then 16 else 8) ≤ p.poolBytes
  | _, _, _ => True

theorem rule_sound (slots : Array Addr) (e : Env) (i j : Instr) (rule : Rule)
    (checked : checkRule slots e i j rule = true)
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (s t : Arm64.State)
    (related : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (guards : Guards p resume i j rule s t) :
    Related resume p.oldPool p.newPool (p.Rel resume) (afterRule e i rule) (exec i s) (exec j t) := by
  cases rule <;> dsimp only [checkRule] at checked
  case pure =>
    obtain ⟨rfl, accepted⟩ : i = j ∧ checkPure e i = true := by simpa using checked
    exact pure_sound related i accepted
  all_goals
    split at checked <;> simp only [Bool.false_eq_true, Bool.and_eq_true, Bool.or_eq_true, decide_eq_true_eq,
      beq_iff_eq, and_assoc] at checked
  · rcases checked with ⟨rfl, rfl, rfl, rfl, rfl, _, frame, link⟩
    exact save_link_sound related _ frame link guards
  · rcases checked with ⟨rfl, rfl, rfl, rfl, rfl, _, frame⟩
    exact restore_link_sound related _ frame guards
  · rcases checked with ⟨rfl, rfl, typed⟩
    exact data_load_sound related _ _ _ _ typed guards
  · rcases checked with ⟨rfl, rfl, typed, stored⟩
    apply data_store_sound related _ _ _ _ typed ?_ guards
    intro notVector
    rcases stored with vector | scalar
    · exact False.elim (notVector vector)
    · exact scalar
  · rcases checked with ⟨rfl, rfl, rfl, valid⟩
    exact adr_sound related _ valid _ _ guards
  · rcases checked with ⟨rfl, rfl, rfl, rfl, rfl, rfl, dst, base, pool, index⟩
    exact pool_add_sound related _ _ _ dst base pool index
  · rcases checked with ⟨rfl, rfl, valid, typed⟩
    obtain ⟨offset, addr, inside⟩ := guards
    exact pool_load_sound related _ _ _ valid _ typed offset addr inside
  · rcases checked with ⟨rfl, rfl⟩
    exact related.pc _ _
  · rcases checked with ⟨rfl, rfl⟩
    exact call_sound related _ _ guards
  · rcases checked with ⟨rfl, rfl, rfl, rfl, typed⟩
    exact (return_sound related typed).1
  · exact related.pc _ _
  · rcases checked with ⟨rfl, rfl, _⟩
    exact related.pc _ _
  · rcases checked with ⟨rfl, rfl, _⟩
    exact related.pc _ _
  · rcases checked with ⟨rfl, rfl⟩
    obtain ⟨offset, oldAddress, newAddress, inside⟩ := guards
    exact literal_load_sound related _ _ _ _ offset oldAddress newAddress inside

end Layout.AddressUse
