import Layout.UseChecker
import Layout.Partition
import Layout.FrameRegister

-- @ref LLP 0002.003#34-producers — [inferred] check finite per-PC address types and every syntactic control-flow edge.
namespace Layout.AddressUse
open Validator Arm64

def flows (source into : Env) : Bool :=
  (List.finRange 31).all fun r => into r == .dead || source r == into r

theorem flows_sound (source into : Env) (checked : flows source into = true)
    (resume : Addr → Addr → Prop) (oldPool newPool : Addr) (memory : Mem → Mem → Prop)
    (s t : Arm64.State) (related : Related resume oldPool newPool memory source s t) :
    Related resume oldPool newPool memory into s t := by
  refine ⟨?_, related.sp, related.flags, related.vectors, related.mem⟩
  intro r
  have check := List.all_eq_true.mp checked r (by simp)
  simp only [Bool.or_eq_true, beq_iff_eq] at check
  rcases check with dead | same
  · simp [dead, value]
  · rw [← same]
    exact related.regs r

def deleted (c : Certificate) (word : Nat) : Bool :=
  c.blocks.any fun b => decide (b.edit = .deleteJump) && word == b.oldStart+b.words-1

def checkRow (old new : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate)
    (word : Nat) : Bool :=
  match uses.row? word, old[word]?.bind decode with
  | some row, some i =>
    row.before.size == 31 &&
    if deleted c word then row.rule == .jump && checkRule uses.slots row.env i i row.rule
    else match c.relocate (4*word) with
    | some newPC => newPC % 4 == 0 &&
      match new[newPC/4]?.bind decode with
      | some j => checkRule uses.slots row.env i j row.rule
      | none => false
    | none => false
  | _, _ => false

def continuations (old : Array (BitVec 32)) (codeWords : Nat) : List Nat :=
  (List.range codeWords).filterMap fun word =>
    match old[word]?.bind decode with
    | some (.branch true _) => some (4*(word+1))
    | _ => none

def successors (returns : List Nat) (pc : Nat) : Instr → List Nat
  | .branch _ off => [target pc off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off =>
    [target pc off, pc+4]
  | .branchReg 30 true => returns
  | .branchReg .. => []
  | _ => [pc+4]

def checkEdges (old : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate)
    (returns : List Nat) (word : Nat) : Bool :=
  match uses.row? word, old[word]?.bind decode with
  | some row, some i =>
    (successors returns (4*word) i).all fun dst =>
      dst % 4 == 0 && dst/4 < c.oldCodeWords &&
      match uses.row? (dst/4) with
      | some next => flows (afterRule row.env i row.rule) next.env
      | none => false
  | _, _ => false

/-- Refines observes x0–x2 and requires the reserved/callee-saved registers.
Caller scratch registers may contain dead translated addresses at return. -/
def exitEnv : Env := fun r =>
  if r.val = 30 then .link else if r.val ≤ 2 ∨ 18 ≤ r.val then .data else .dead

def checkExit (old : Array (BitVec 32)) (uses : UseCertificate) (word : Nat) : Bool :=
  match uses.row? word, old[word]?.bind decode with
  | some row, some (.branchReg 30 true) => flows row.env exitEnv
  | some _, some _ => true
  | _, _ => false

/-- This checks type flow, not the guards listed in UseChecker.Guards. The
missing guard discharge is a separate, visible component of the pilot. -/
def checkUses (old new : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate) : Bool :=
  (uses.rows.size == c.oldCodeWords && checkFrameRegister old c.oldCodeWords) &&
  (List.range c.oldCodeWords).all (checkRow old new c uses) &&
  (List.range c.oldCodeWords).all (checkEdges old c uses (continuations old c.oldCodeWords)) &&
  (List.range c.oldCodeWords).all (checkExit old uses)

def checkBlockRow (old new : Array (BitVec 32)) (uses : UseCertificate) (b : Block) (k : Nat) : Bool :=
  match uses.row? (b.oldStart+k), old[b.oldStart+k]?.bind decode with
  | some row, some i => row.before.size == 31 &&
    if decide (b.edit = .deleteJump) && k+1 == b.words then
      row.rule == .jump && checkRule uses.slots row.env i i row.rule
    else match new[b.newStart+k]?.bind decode with
    | some j => checkRule uses.slots row.env i j row.rule
    | none => false
  | _, _ => false

def checkBlockRows (old new : Array (BitVec 32)) (uses : UseCertificate) (b : Block) : Bool :=
  (List.range b.words).all (checkBlockRow old new uses b)

/-- Block traversal avoids a block search at every word. Layout.check supplies
the partition theorem that justifies using b.oldStart+k as the row coordinate. -/
def checkUsesFast (old new : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate) : Bool :=
  (uses.rows.size == c.oldCodeWords && checkFrameRegister old c.oldCodeWords) && c.blocks.all (checkBlockRows old new uses) &&
  (List.range c.oldCodeWords).all (checkEdges old c uses (continuations old c.oldCodeWords)) &&
  (List.range c.oldCodeWords).all (checkExit old uses)

theorem checkUsesFast_rule (old new : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate)
    (layout : Layout.check old new c = true) (checked : checkUsesFast old new c uses = true)
    (b : Block) (member : b ∈ c.blocks.toList) (k : Nat) (inside : k < b.words)
    (row : Row) (i : Instr) (atRow : uses.row? (b.oldStart+k) = some row)
    (decoded : old[b.oldStart+k]?.bind decode = some i)
    (retained : ¬ (b.edit = .deleteJump ∧ k+1 = b.words)) :
    ∃ j, new[b.newStart+k]?.bind decode = some j ∧
      checkRule uses.slots row.env i j row.rule = true ∧
      c.relocate (4*(b.oldStart+k)) = some (4*(b.newStart+k)) := by
  simp only [checkUsesFast, Bool.and_eq_true] at checked
  have blockChecked := Array.all_eq_true_iff_forall_mem.mp checked.1.1.2 b (by simpa using member)
  have rowChecked := List.all_eq_true.mp blockChecked k (List.mem_range.mpr inside)
  have noDelete : (decide (b.edit = .deleteJump) && k+1 == b.words) = false := by
    by_cases edit : b.edit = .deleteJump
    · have index : k+1 ≠ b.words := fun eq => retained ⟨edit, eq⟩
      simp [edit, index]
    · simp [edit]
  simp only [checkBlockRow, atRow, decoded, noDelete, Bool.false_eq_true, ite_false,
    Bool.and_eq_true] at rowChecked
  cases hj : new[b.newStart+k]?.bind decode with
  | none => simp [hj] at rowChecked
  | some j =>
    refine ⟨j, rfl, by simpa [hj] using rowChecked.2, ?_⟩
    have mapped := relocate_word old new c layout b member (b.oldStart+k) (by omega) (by omega)
    simpa using mapped

theorem checkUses_rows (old new : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate)
    (checked : checkUses old new c uses = true) (word : Nat) (inside : word < c.oldCodeWords) :
    checkRow old new c uses word = true ∧
    checkEdges old c uses (continuations old c.oldCodeWords) word = true := by
  simp only [checkUses, Bool.and_eq_true] at checked
  exact ⟨List.all_eq_true.mp checked.1.1.2 word (List.mem_range.mpr inside),
    List.all_eq_true.mp checked.1.2 word (List.mem_range.mpr inside)⟩

theorem checkExit_registers (old : Array (BitVec 32)) (uses : UseCertificate) (word : Nat)
    (row : Row) (atRow : uses.row? word = some row)
    (decoded : old[word]?.bind decode = some (.branchReg 30 true))
    (checked : checkExit old uses word = true)
    (resume : Addr → Addr → Prop) (oldPool newPool : Addr) (memory : Mem → Mem → Prop)
    (s t : Arm64.State) (related : Related resume oldPool newPool memory row.env s t) :
    ∀ r : Fin 31, r.val ≤ 2 ∨ (18 ≤ r.val ∧ r.val ≤ 29) → s.x r = t.x r := by
  simp only [checkExit, atRow, decoded] at checked
  have exitRel := flows_sound _ _ checked resume oldPool newPool memory s t related
  intro r observed
  have data : exitEnv r = .data := by unfold exitEnv; split <;> simp_all; omega
  simpa only [data, value] using exitRel.regs r

theorem checkRow_paired (old new : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate)
    (word : Nat) (row : Row) (i : Instr)
    (atRow : uses.row? word = some row) (decoded : old[word]?.bind decode = some i)
    (retained : deleted c word = false) (checked : checkRow old new c uses word = true) :
    ∃ newPC j, c.relocate (4*word) = some newPC ∧ newPC % 4 = 0 ∧
      new[newPC/4]?.bind decode = some j ∧ checkRule uses.slots row.env i j row.rule = true := by
  simp only [checkRow, atRow, decoded, retained, Bool.false_eq_true, ite_false,
    Bool.and_eq_true] at checked
  cases atPC : c.relocate (4*word) with
  | none => simp [atPC] at checked
  | some pc =>
    simp only [atPC, Bool.and_eq_true, beq_iff_eq] at checked
    cases hj : new[pc/4]?.bind decode with
    | none => simp [hj] at checked
    | some j => exact ⟨pc, j, rfl, checked.2.1, hj, by simpa [hj] using checked.2.2⟩

theorem checkEdges_flow (old : Array (BitVec 32)) (c : Certificate) (uses : UseCertificate)
    (returns : List Nat) (word : Nat) (row : Row) (i : Instr) (dst : Nat)
    (atRow : uses.row? word = some row) (decoded : old[word]?.bind decode = some i)
    (edge : dst ∈ successors returns (4*word) i)
    (checked : checkEdges old c uses returns word = true) :
    ∃ next, uses.row? (dst/4) = some next ∧
      flows (afterRule row.env i row.rule) next.env = true := by
  simp only [checkEdges, atRow, decoded] at checked
  have check := List.all_eq_true.mp checked dst edge
  simp only [Bool.and_eq_true] at check
  cases hn : uses.row? (dst/4) with
  | none => simp [hn] at check
  | some next => exact ⟨next, rfl, by simpa [hn] using check.2⟩

/-- Acceptance supplies both the checked instruction rule and the next type
environment. Guards remain an explicit premise; this does not claim Transfer. -/
theorem checked_retained_step (old new : Array (BitVec 32)) (c : Certificate)
    (uses : UseCertificate) (accepted : checkUses old new c uses = true)
    (word : Nat) (inside : word < c.oldCodeWords) (row : Row) (i : Instr)
    (atRow : uses.row? word = some row) (decoded : old[word]?.bind decode = some i)
    (retained : deleted c word = false)
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (s t : Arm64.State)
    (related : Related resume p.oldPool p.newPool (p.Rel resume) row.env s t)
    (guards : ∀ j, ∀ newPC, c.relocate (4*word) = some newPC →
      new[newPC/4]?.bind decode = some j → Guards p resume i j row.rule s t) :
    ∃ newPC j, c.relocate (4*word) = some newPC ∧
      new[newPC/4]?.bind decode = some j ∧
      ∀ dst ∈ successors (continuations old c.oldCodeWords) (4*word) i,
        ∃ next, uses.row? (dst/4) = some next ∧
          Related resume p.oldPool p.newPool (p.Rel resume) next.env (exec i s) (exec j t) := by
  obtain ⟨checkedRow, edges⟩ := checkUses_rows old new c uses accepted word inside
  obtain ⟨pc, j, relocated, _, newDecoded, checked⟩ :=
    checkRow_paired old new c uses word row i atRow decoded retained checkedRow
  have nextRel := rule_sound uses.slots row.env i j row.rule checked p resume s t related
    (guards j pc relocated newDecoded)
  refine ⟨pc, j, relocated, newDecoded, ?_⟩
  intro dst member
  obtain ⟨next, atNext, flow⟩ := checkEdges_flow old c uses _ word row i dst atRow decoded member edges
  exact ⟨next, atNext, flows_sound _ _ flow _ _ _ _ _ _ nextRel⟩

end Layout.AddressUse
