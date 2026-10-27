import Layout.LiveRules
import Layout.Bounds
import Layout.PCRelation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] a checked opaque return link supplies the CFG edge required by the finite pool-range invariant.
namespace Layout.AddressUse
open Validator Arm64

theorem continuation_member (old : Array (BitVec 32)) (codeWords word : Nat) (off : Addr)
    (inside : word < codeWords) (decoded : old[word]?.bind decode = some (.branch true off)) :
    4*(word+1) ∈ continuations old codeWords := by
  apply List.mem_filterMap.mpr
  exact ⟨word, List.mem_range.mpr inside, by simp [decoded]⟩

theorem resume_internal_edge (old new : Array (BitVec 32)) (c : Certificate)
    (checked : Layout.check old new c = true) (oldBase newBase external a b : Addr)
    (related : Resume old c oldBase newBase external a b) (internal : a ≠ external) :
    ∃ dst ∈ continuations old c.oldCodeWords, a = oldBase+BitVec.ofNat 64 dst := by
  rcases related with external | ⟨block, member, off, decoded, ha, _⟩
  · exact False.elim (internal external.1)
  · obtain ⟨positive,bounds,_⟩ := checked_block_bounds old new c checked block member
    exact ⟨4*(block.oldStart+block.words-1+1),
      continuation_member old c.oldCodeWords _ off (by omega) decoded, ha⟩

/-- The certificate rejects all other indirect branches. Ordinary instructions
advance PC even when their register/memory effects need a separate proof. -/
def ControlAllowed : Instr → Prop
  | .branchReg rn ret => rn = 30 ∧ ret = true
  | _ => True

theorem checked_control_allowed (slots : Array Addr) (e : Env) (i j : Instr) (rule : Rule)
    (checked : checkRule slots e i j rule = true) : ControlAllowed i := by
  cases i <;> try trivial
  case branchReg rn ret =>
    cases rule <;> simp [checkRule, checkPure, pureEffect] at checked
    cases j <;> simp at checked
    simp only [and_assoc] at checked
    exact ⟨checked.1, checked.2.2.1⟩

theorem successor_coordinate (old new : Array (BitVec 32)) (c : Certificate)
    (checked : Layout.check old new c = true) (oldBase newBase external : Addr)
    (word : Nat) (i : Instr) (s t : Arm64.State)
    (atPC : s.pc = oldBase+BitVec.ofNat 64 (4*word)) (allowed : ControlAllowed i)
    (links : Resume old c oldBase newBase external (s.readX 30) (t.readX 30))
    (pending : (exec i s).pc ≠ external) :
    ∃ dst ∈ successors (continuations old c.oldCodeWords) (4*word) i,
      (exec i s).pc = oldBase+BitVec.ofNat 64 dst := by
  cases i
  case branch link off =>
    refine ⟨target (4*word) off, by simp [successors], ?_⟩
    cases link <;> simpa [exec, atPC] using target_at_base oldBase (4*word) off
  case branchCond cond off =>
    simp only [exec] at pending ⊢
    split
    · exact ⟨target (4*word) off, by simp [successors], by rw [atPC, target_at_base]⟩
    · exact ⟨4*word+4, by simp [successors], by rw [atPC]; simp [BitVec.ofNat_add, BitVec.add_assoc]⟩
  case compareBranch w nz rt off =>
    simp only [exec] at pending ⊢
    split
    · exact ⟨target (4*word) off, by simp [successors], by rw [atPC, target_at_base]⟩
    · exact ⟨4*word+4, by simp [successors], by rw [atPC]; simp [BitVec.ofNat_add, BitVec.add_assoc]⟩
  case testBranch nz rt bit off =>
    simp only [exec] at pending ⊢
    split
    · exact ⟨target (4*word) off, by simp [successors], by rw [atPC, target_at_base]⟩
    · exact ⟨4*word+4, by simp [successors], by rw [atPC]; simp [BitVec.ofNat_add, BitVec.add_assoc]⟩
  case branchReg rn ret =>
    obtain ⟨rfl,rfl⟩ := allowed
    obtain ⟨dst,member,address⟩ := resume_internal_edge old new c checked oldBase newBase external _ _ links pending
    exact ⟨dst, member, address⟩
  all_goals exact ⟨4*word+4, by simp [successors], by simp [exec, atPC, BitVec.ofNat_add, BitVec.add_assoc]⟩

def checkLinkRegister (uses : UseCertificate) : Bool :=
  (List.range uses.rows.size).all fun word =>
    match uses.row? word with | some row => tag row.env 30 == .link | none => false

theorem link_register_checked (uses : UseCertificate) (checked : checkLinkRegister uses = true)
    (word : Nat) (inside : word < uses.rows.size) (row : Row) (atRow : uses.row? word = some row) :
    tag row.env 30 = .link := by
  have accepted := List.all_eq_true.mp checked word (List.mem_range.mpr inside)
  simpa [atRow] using accepted

/-- Local embedding of an actual old instruction into the checked bounds CFG.
Saved-link provenance discharges RET edge membership; it is not a fresh CFG
assumption. Fetch placement and the memory relation still belong to the global
simulation invariant. -/
theorem checked_bounds_step (old new : Array (BitVec 32)) (c : Certificate)
    (layout : Layout.check old new c = true) (uses : UseCertificate)
    (accepted : checkUsesFast old new c uses = true)
    (bounds : Bounds.Certificate) (boundsAccepted : Bounds.check old c bounds = true)
    (oldBase newBase external : Addr) (word : Nat) (inside : word < c.oldCodeWords)
    (row : Row) (i j : Instr) (atRow : uses.row? word = some row)
    (decoded : old[word]?.bind decode = some i) (ruleChecked : checkRule uses.slots row.env i j row.rule = true)
    (s t : Arm64.State) (atPC : s.pc = oldBase+BitVec.ofNat 64 (4*word))
    (policy : MemoryPolicy) (initialized : Addr → Bool)
    (related : Related (Resume old c oldBase newBase external) policy.oldPool policy.newPool
      (policy.LiveRel (Resume old c oldBase newBase external) initialized) row.env s t)
    (linkTyped : tag row.env 30 = .link) (pending : (exec i s).pc ≠ external)
    (facts : Bounds.At bounds (oldBase+BitVec.ofNat 64 (4*c.oldCodeWords)) ⟨word,s⟩) :
    ∃ next : Bounds.Point, next.machine = exec i s ∧
      Nonempty (Bounds.Step old c oldBase ⟨word,s⟩ next) ∧
      Bounds.At bounds (oldBase+BitVec.ofNat 64 (4*c.oldCodeWords)) next := by
  have links := related.read_kind 30 (by decide)
  rw [linkTyped] at links
  obtain ⟨dst, edge, address⟩ := successor_coordinate old new c layout oldBase newBase external word i s t atPC
    (checked_control_allowed uses.slots row.env i j row.rule ruleChecked) links pending
  simp only [checkUsesFast, Bool.and_eq_true] at accepted
  have edges := List.all_eq_true.mp accepted.1.2 word (List.mem_range.mpr inside)
  simp only [checkEdges, atRow, decoded] at edges
  have edgeCheck := List.all_eq_true.mp edges dst edge
  have aligned : dst%4 = 0 := by
    simp only [Bool.and_eq_true, beq_iff_eq] at edgeCheck
    exact edgeCheck.1.1
  have coordinate : 4*(dst/4) = dst := by omega
  let next : Bounds.Point := ⟨dst/4,exec i s⟩
  have step : Bounds.Step old c oldBase ⟨word,s⟩ next := {
    inside := inside, instruction := i, decoded := decoded, executed := rfl, oldPC := atPC
    newPC := by simpa only [next, coordinate] using address
    edge := by simpa only [next, coordinate] using edge }
  exact ⟨next,rfl,⟨step⟩,Bounds.step_facts old c bounds boundsAccepted oldBase _ _ step facts⟩

end Layout.AddressUse
