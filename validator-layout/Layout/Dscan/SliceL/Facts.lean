import Layout.Dscan.Slices

/-! [inferred] Local checker consequences for link instructions and the
separate BL block named by a saved return address.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive control facts from checked words, including opaque-block exclusion.
-/
namespace Layout.Dscan.SliceL
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option maxRecDepth 1000000

structure Checked (c : Candidate) : Prop where
  oldSize : c.map.oldCodeWords ≤ oldWords.size
  newSize : c.map.newCodeWords ≤ c.words.size
  partitions : Layout.partitions c.map = true
  blocks : c.map.blocks.all (fun b => Layout.block c.map oldWords c.words b ||
    opaqueBlock oldWords c.words b) = true

theorem checked_facts {c : Candidate} (h : check c = true) : Checked c := by
  simp only [check, structural, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq,
    and_assoc] at h
  obtain ⟨_, _, _, _, oldSize, newSize, _, _, partitions, _, _, _, blocks, _⟩ := h
  exact ⟨oldSize, newSize, partitions, blocks⟩

theorem block_bounds {c : Candidate} (h : check c = true) (b : Block)
    (member : b ∈ c.map.blocks.toList) :
    0 < b.words ∧ b.oldStart+b.words ≤ c.map.oldCodeWords ∧
      b.newStart+b.newWords ≤ c.map.newCodeWords := by
  obtain ⟨oldChain, positive, _, perm, newChain⟩ :=
    partitions_facts c.map (checked_facts h).partitions
  exact ⟨positive b member,
    (chain_bounds _ _ _ _ _ oldChain b member).2,
    (chain_bounds _ _ _ _ _ newChain b ((physical_members c.map perm b).mpr member)).2⟩

theorem decoded_block {c : Candidate} (h : check c = true) (b : Block)
    (member : b ∈ c.map.blocks.toList) (k : Nat) (inside : k < b.words)
    (i : Instr) (decoded : oldWords[b.oldStart+k]?.bind decode = some i) :
    Layout.block c.map oldWords c.words b = true := by
  have accepted := Array.all_eq_true_iff_forall_mem.mp (checked_facts h).blocks b
    (by simpa using member)
  simp only [Bool.or_eq_true] at accepted
  rcases accepted with good | hole
  · exact good
  · simp only [opaqueBlock, Bool.and_eq_true] at hole
    have all := hole.2
    have word := List.all_eq_true.mp all k (List.mem_range.mpr inside)
    cases ho : oldWords[b.oldStart+k]? with
    | none => simp [ho] at decoded
    | some w =>
      have dec : decode w = some i := by simpa [ho] using decoded
      cases hn : c.words[b.newStart+k]? <;> simp [ho, hn, dec] at word

theorem leader_bound {c : Candidate} (h : check c = true) (o : Nat)
    (leader : c.map.isLeader o = true) : o < 4*c.map.oldCodeWords := by
  obtain ⟨j, member, eq⟩ := Array.any_eq_true.mp leader
  have bounds := block_bounds h c.map.blocks[j] (by simp)
  simp only [beq_iff_eq] at eq
  omega

theorem link_terminator {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (k : Nat) (inside : k < b.words) (i : Instr)
    (decoded : oldWords[b.oldStart+k]?.bind decode = some i)
    (kind : stepClass i = .link) : k+1 = b.words := by
  by_cases last : k+1 = b.words
  · exact last
  have bodyAccepted : body c.map oldWords c.words b = true := by
    exact (Bool.and_eq_true_iff.mp facts.checked).1
  have word := List.all_eq_true.mp bodyAccepted k (List.mem_range.mpr (by omega))
  cases i <;> simp_all [stepClass, ordinary]

theorem link_instruction {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (i : Instr) (decoded : oldWords[b.oldStart+b.words-1]?.bind decode = some i)
    (kind : stepClass i = .link) :
    b.edit = .unchanged ∧ instruction c.map oldWords c.words
      (b.oldStart+b.words-1) (b.newStart+b.words-1) = true ∨
    b.edit = .insertJump ∧ instruction c.map oldWords c.words
      (b.oldStart+b.words-1) (b.newStart+b.words-1) = true := by
  have h := facts.checked
  cases edit : b.edit
  · exact Or.inl ⟨rfl, (facts.unchanged edit).1⟩
  · cases i <;> simp_all [stepClass, Layout.block, complement]
  · cases i <;> simp_all [stepClass, Layout.block]
    rename_i link off
    cases link <;> simp_all
  · exact Or.inr ⟨rfl, (facts.inserted edit).1⟩

theorem instruction_ret (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (decoded : old[o]?.bind decode = some (.branchReg 30 true))
    (h : instruction c old new o n = true) :
    new[n]?.bind decode = some (.branchReg 30 true) := by
  unfold instruction at h
  cases ho : old[o]? with
  | none => simp [ho] at decoded
  | some a =>
    have da : decode a = some (.branchReg 30 true) := by simpa [ho] using decoded
    cases hn : new[n]? with
    | none => simp [ho, hn] at h
    | some z =>
      cases dz : decode z with
      | none =>
        rw [ho, hn] at h
        dsimp only at h
        rw [da, dz] at h
        contradiction
      | some j =>
        rw [ho, hn] at h
        dsimp only at h
        rw [da, dz] at h
        cases j
        case branchReg rn ret =>
          by_cases rnEq : rn = 30#5
          · subst rn
            cases ret
            · have bad : false = true := h
              cases bad
            · exact dz
          · unfold instruction.match_1 at h
            dsimp only [instruction._sparseCasesOn_1, instruction._sparseCasesOn_2,
              instruction._sparseCasesOn_10, instruction._sparseCasesOn_11] at h
            rw [dite_eq_right rnEq] at h
            cases h
        all_goals
          have bad : false = true := h
          cases bad

theorem old_inside {c : Candidate} {e : Entry c} (p : Pairing e) (h : check c = true)
    (o : Nat) (small : o < 4*c.map.oldCodeWords) :
    InsideImage oldImage.words p.a.imageBase (p.a.imageBase+BitVec.ofNat 64 o) := by
  have size := (checked_facts h).oldSize
  have wrap := p.artifact.noWrap
  rw [p.artifact.extent] at wrap
  have bound : o < 4*oldImage.words.length := by
    change c.map.oldCodeWords ≤ oldImage.words.length at size
    omega
  rw [InsideImage, coordinate_toNat p.a.imageBase o (by omega)]
  omega

theorem new_codePC {c : Candidate} (e : Entry c) (h : check c = true)
    (word : Nat) (small : word < c.map.newCodeWords) :
    CodePC c.artifact.words c.artifact.codeBitmap e.a.imageBase
      (e.a.imageBase+BitVec.ofNat 64 (4*word)) := by
  have size := (checked_facts h).newSize
  have wrap := e.artifact.noWrap
  rw [e.artifact.extent] at wrap
  change e.a.imageBase.toNat+4*c.words.size ≤ 2^64 at wrap
  have coord := coordinate_toNat e.a.imageBase (4*word) (by omega)
  refine ⟨?_, ?_, ?_⟩
  · rw [coord]
    have := e.artifact.aligned
    omega
  · change e.a.imageBase.toNat ≤ _ ∧ _ < e.a.imageBase.toNat+4*c.words.size
    rw [coord]
    omega
  · change (List.replicate c.map.newCodeWords true ++
      List.replicate (c.words.size-c.map.newCodeWords) false)[_]? = some true
    rw [coord]
    have index : (e.a.imageBase.toNat+4*word-e.a.imageBase.toNat)/4 = word := by omega
    rw [index, List.getElem?_append_left (by simpa using small)]
    simp [small]

end Layout.Dscan.SliceL
