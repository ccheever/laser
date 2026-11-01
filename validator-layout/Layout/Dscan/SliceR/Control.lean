import Layout.Dscan.Slices

/-! [inferred] Local address-step adapters use the frozen block facts, including
an inserted jump after an address terminator. They never require Layout.check.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve actual coordinates and every administrative instruction.
-/
namespace Layout.Dscan.SliceR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem checked_sizes {c : Candidate} (checked : check c = true) :
    c.map.oldCodeWords = 4423 ∧ c.map.newCodeWords ≤ c.words.size := by
  simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
  refine ⟨checked.1.1.1,?_⟩
  have structural := checked.1.2
  simp only [Dscan.structural,Bool.and_eq_true,decide_eq_true_eq] at structural
  exact structural.1.1.1.1.1.1.1.2

theorem address_instruction {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (j : Nat) (inside : j < b.words) (rd : Reg) (off : Addr)
    (decoded : oldWords[b.oldStart+j]?.bind decode = some (.adr false rd off)) :
    instruction c.map oldWords c.words (b.oldStart+j) (b.newStart+j) = true := by
  by_cases body : j+1 < b.words
  · have checkedBody := (Bool.and_eq_true_iff.mp facts.checked).1
    unfold Layout.body at checkedBody
    have cell := List.all_eq_true.mp checkedBody j (List.mem_range.mpr (by omega))
    simpa only [decoded] using cell
  · have oldLast : b.oldStart+b.words-1 = b.oldStart+j := by omega
    have newLast : b.newStart+b.words-1 = b.newStart+j := by omega
    cases edit : b.edit with
    | unchanged => simpa only [oldLast,newLast] using (facts.unchanged edit).1
    | insertJump => simpa only [oldLast,newLast] using (facts.inserted edit).1
    | complement =>
      have bad := facts.complemented edit
      simp only [Layout.complement,oldLast,decoded] at bad
      contradiction
    | deleteJump =>
      obtain ⟨jump,bad,_,_⟩ := facts.deleted edit
      rw [oldLast,decoded] at bad
      cases bad

/-- [inferred] Either the paired ADR falls directly into the relocated old
successor, or its local successor is the checked administrative B. -/
theorem address_continuation {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (j : Nat) (inside : j < b.words) (rd : Reg) (off : Addr)
    (decoded : oldWords[b.oldStart+j]?.bind decode = some (.adr false rd off)) :
    (c.map.relocate (4*(b.oldStart+j+1)) = some (4*(b.newStart+j+1))) ∨
    (b.edit = .insertJump ∧ j+1 = b.words ∧ ∃ dst,
      c.map.relocate (4*(b.oldStart+j+1)) = some dst ∧
      jumpTo c.words (b.newStart+j+1) dst = true) := by
  by_cases body : j+1 < b.words
  · exact Or.inl (by simpa only [Nat.add_assoc] using facts.bodyNext j body)
  · have last : j+1 = b.words := by omega
    have oldLast : b.oldStart+b.words-1 = b.oldStart+j := by omega
    cases edit : b.edit with
    | unchanged =>
      have fall := (facts.unchanged edit).2 (.adr false rd off) (by simpa only [oldLast] using decoded)
      simp only [fallthrough,Bool.and_eq_true,beq_iff_eq] at fall
      exact Or.inl (by simpa only [←last,Nat.add_assoc] using fall.2)
    | insertJump =>
      obtain ⟨_,_,dst,mapped,jump⟩ := facts.inserted edit
      exact Or.inr ⟨rfl,last,dst,by simpa only [←last,Nat.add_assoc] using mapped,
        by simpa only [←last,Nat.add_assoc] using jump⟩
    | complement =>
      have bad := facts.complemented edit
      simp only [Layout.complement,oldLast,decoded] at bad
      contradiction
    | deleteJump =>
      obtain ⟨jump,bad,_,_⟩ := facts.deleted edit
      rw [oldLast,decoded] at bad
      cases bad

theorem address_bound {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (j : Nat) (inside : j < b.words) (rd : Reg) (off : Addr)
    (decoded : oldWords[b.oldStart+j]?.bind decode = some (.adr false rd off)) :
    b.newStart+j < c.map.newCodeWords := by
  have bound := facts.newBound
  cases edit : b.edit with
  | unchanged => simp only [Block.newWords,edit] at bound; omega
  | complement => simp only [Block.newWords,edit] at bound; omega
  | insertJump => simp only [Block.newWords,edit] at bound; omega
  | deleteJump =>
    have earlier : j+1 < b.words := by
      by_cases earlier : j+1 < b.words
      · exact earlier
      · exfalso
        have oldLast : b.oldStart+b.words-1 = b.oldStart+j := by omega
        obtain ⟨jump,bad,_,_⟩ := facts.deleted edit
        rw [oldLast,decoded] at bad
        cases bad
    simp only [Block.newWords,edit] at bound
    omega

theorem code_pc {c : Candidate} (checked : check c = true) (e : Entry c)
    (word : Nat) (inside : word < c.map.newCodeWords) :
    CodePC c.artifact.words c.artifact.codeBitmap e.a.imageBase
      (e.a.imageBase+BitVec.ofNat 64 (4*word)) := by
  have sizes := checked_sizes checked
  have extent : e.a.imageBytes = 4*c.words.size := by simpa only [Candidate.artifact,Layout.artifact,Array.length_toList] using e.artifact.extent
  have nowrap := e.artifact.noWrap
  have coord := coordinate_toNat e.a.imageBase (4*word) (by omega)
  refine ⟨?_,?_,?_⟩
  · rw [coord]
    have aligned := e.artifact.aligned
    omega
  · change e.a.imageBase.toNat ≤ _ ∧ _ < e.a.imageBase.toNat+4*c.words.toList.length
    rw [coord,Array.length_toList]
    omega
  · change (List.replicate c.map.newCodeWords true ++
      List.replicate (c.words.size-c.map.newCodeWords) false)[_]? = some true
    rw [coord]
    have index : (e.a.imageBase.toNat+4*word-e.a.imageBase.toNat)/4 = word := by omega
    rw [index,List.getElem?_append_left (by simpa using inside)]
    simp only [List.getElem?_replicate,inside,ite_true]

theorem shifted_pool {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) (s t : Arm64.State) (o n : Nat) (off off' : Addr)
    (targets : dataTarget c.map oldWords c.words (4*o) (4*n) off off' = true)
    (oldPC : s.pc = p.a.imageBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = e.a.imageBase+BitVec.ofNat 64 (4*n)) :
    value p.resume p.policy.oldPool p.policy.newPool .pool (s.pc+off) (t.pc+off') := by
  have suffix := dataTarget_guard c.map oldWords c.words o n off off' targets
    p.resume p.a.imageBase e.a.imageBase s t oldPC newPC
  obtain ⟨delta,oldEq,newEq⟩ := suffix
  have oldCode := (checked_sizes checked).1
  refine ⟨delta-6416,?_,?_⟩
  · rw [oldEq,p.oldPool,oldCode]
    simp only [show 4*4423 = 17692 from rfl]
    change p.a.imageBase+17692+delta = p.a.imageBase+24108+(delta-6416)
    calc
      _ = p.a.imageBase+((24108 : Addr)+(-6416))+delta := rfl
      _ = _ := by simp only [BitVec.sub_eq_add_neg]; ac_rfl
  · rw [newEq,p.newPool,newPoolOffset]
    have split : 4*c.map.newCodeWords+(24108-4*4423) = 4*c.map.newCodeWords+6416 := by omega
    rw [split,BitVec.ofNat_add]
    have cancel : (6416 : Addr)+(delta-6416) = delta := by
      rw [BitVec.add_comm,BitVec.sub_add_cancel]
    simp only [BitVec.add_assoc]
    exact congrArg (fun x => e.a.imageBase+(BitVec.ofNat 64 (4*c.map.newCodeWords)+x)) cancel.symm

end Layout.Dscan.SliceR
