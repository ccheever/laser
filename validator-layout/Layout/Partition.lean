import Layout.Checker

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] derive layout coordinates from executable finite checks.
namespace Layout

theorem chain_extent (start size : Block → Nat) (bs : List Block) (cursor finish : Nat)
    (checked : chain start size cursor bs finish = true) :
    finish = cursor + (bs.map size).sum := by
  induction bs generalizing cursor with
  | nil =>
    have h : cursor = finish := by simpa only [chain, beq_iff_eq] using checked
    simpa only [List.map_nil, List.sum_nil, Nat.add_zero] using h.symm
  | cons b bs ih =>
    simp only [chain, Bool.and_eq_true, beq_iff_eq] at checked
    have rest := ih (cursor+size b) checked.2
    simpa [List.map_cons, List.sum_cons, Nat.add_assoc] using rest

theorem chain_bounds (start size : Block → Nat) (bs : List Block) (cursor finish : Nat)
    (checked : chain start size cursor bs finish = true) (b : Block) (member : b ∈ bs) :
    cursor ≤ start b ∧ start b + size b ≤ finish := by
  induction bs generalizing cursor with
  | nil => simp at member
  | cons head tail ih =>
    simp only [chain, Bool.and_eq_true, beq_iff_eq] at checked
    rcases List.mem_cons.mp member with rfl | member
    · have rest := chain_extent start size tail (cursor+size b) finish checked.2
      constructor <;> omega
    · have rest := ih (cursor+size head) checked.2 member
      constructor <;> omega

theorem chain_covers (start size : Block → Nat) (bs : List Block) (cursor finish word : Nat)
    (checked : chain start size cursor bs finish = true) (lo : cursor ≤ word) (hi : word < finish) :
    ∃ b ∈ bs, start b ≤ word ∧ word < start b + size b := by
  induction bs generalizing cursor with
  | nil => simp [chain] at checked; omega
  | cons b bs ih =>
    simp only [chain, Bool.and_eq_true, beq_iff_eq] at checked
    by_cases inside : word < cursor+size b
    · exact ⟨b, by simp, by omega, by omega⟩
    · obtain ⟨c, member, lower, upper⟩ := ih (cursor+size b) checked.2 (by omega)
      exact ⟨c, by simp [member], lower, upper⟩

theorem chain_unique (start size : Block → Nat) (bs : List Block) (cursor finish word : Nat)
    (checked : chain start size cursor bs finish = true)
    (a b : Block) (ha : a ∈ bs) (hb : b ∈ bs)
    (la : start a ≤ word) (ua : word < start a+size a)
    (lb : start b ≤ word) (ub : word < start b+size b) : a = b := by
  induction bs generalizing cursor with
  | nil => simp at ha
  | cons head tail ih =>
    simp only [chain, Bool.and_eq_true, beq_iff_eq] at checked
    rcases List.mem_cons.mp ha with rfl | tailA
    · rcases List.mem_cons.mp hb with rfl | tailB
      · rfl
      · have bound := chain_bounds start size tail (cursor+size a) finish checked.2 b tailB
        omega
    · rcases List.mem_cons.mp hb with rfl | tailB
      · have bound := chain_bounds start size tail (cursor+size b) finish checked.2 a tailA
        omega
      · exact ih (cursor+size head) checked.2 tailA tailB

theorem permutation_inverses (c : Certificate) (checked : permutation c = true) :
    c.order.size = c.blocks.size ∧ c.positions.size = c.blocks.size ∧
    (∀ i, i < c.blocks.size → ∃ p, c.positions[i]? = some p ∧ c.order[p]? = some i) ∧
    (∀ i, i < c.blocks.size → ∃ p, c.order[i]? = some p ∧ c.positions[p]? = some i) := by
  simp only [permutation, Bool.and_eq_true, beq_iff_eq] at checked
  refine ⟨checked.1.1.1, checked.1.1.2, ?_, ?_⟩
  · intro i hi
    have h := List.all_eq_true.mp checked.1.2 i (List.mem_range.mpr hi)
    simp only [beq_iff_eq] at h
    cases hp : c.positions[i]? with
    | none => simp [hp] at h
    | some p => exact ⟨p, rfl, by simpa [hp] using h⟩
  · intro i hi
    have h := List.all_eq_true.mp checked.2 i (List.mem_range.mpr hi)
    simp only [beq_iff_eq] at h
    cases hp : c.order[i]? with
    | none => simp [hp] at h
    | some p => exact ⟨p, rfl, by simpa [hp] using h⟩

theorem partitions_facts (c : Certificate) (checked : partitions c = true) :
    chain Block.oldStart Block.words 0 c.blocks.toList c.oldCodeWords = true ∧
    (∀ b ∈ c.blocks.toList, 0 < b.words) ∧ c.blocks.isEmpty = false ∧
    permutation c = true ∧
    chain Block.newStart Block.newWords 0 c.physical c.newCodeWords = true := by
  simp only [partitions, Bool.and_eq_true] at checked
  refine ⟨checked.1.1.1.1, ?_, by simpa using checked.1.1.2, checked.1.2, checked.2⟩
  intro b hb
  have h := Array.all_eq_true_iff_forall_mem.mp checked.1.1.1.2 b (by simpa using hb)
  simp only [bne_iff_ne] at h
  omega

theorem check_partitions (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) : partitions c = true := by
  simp only [check, Bool.and_eq_true] at checked
  exact checked.1.1.1.1.2

theorem physical_members (c : Certificate) (checked : permutation c = true) (b : Block) :
    b ∈ c.physical ↔ b ∈ c.blocks.toList := by
  obtain ⟨orderSize, positionsSize, inverse, reverse⟩ := permutation_inverses c checked
  constructor
  · intro member
    obtain ⟨i, _, found⟩ := List.mem_filterMap.mp member
    exact Array.mem_toList_iff.mpr (Array.mem_iff_getElem?.mpr ⟨i, found⟩)
  · intro member
    obtain ⟨i, hi, eq⟩ := Array.mem_iff_getElem.mp (Array.mem_toList_iff.mp member)
    obtain ⟨p, _, atOrder⟩ := inverse i hi
    apply List.mem_filterMap.mpr
    refine ⟨i, ?_, ?_⟩
    · exact Array.mem_toList_iff.mpr (Array.mem_iff_getElem?.mpr ⟨p, atOrder⟩)
    · exact Array.getElem?_eq_some_iff.mpr ⟨hi, eq⟩

theorem checked_block_bounds (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (b : Block) (member : b ∈ c.blocks.toList) :
    0 < b.words ∧ b.oldStart+b.words ≤ c.oldCodeWords ∧
    b.newStart+b.newWords ≤ c.newCodeWords := by
  obtain ⟨oldChain, positive, _, perm, newChain⟩ :=
    partitions_facts c (check_partitions old new c checked)
  exact ⟨positive b member,
    (chain_bounds _ _ _ _ _ oldChain b member).2,
    (chain_bounds _ _ _ _ _ newChain b ((physical_members c perm b).mpr member)).2⟩

theorem checked_old_cover (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (word : Nat) (inside : word < c.oldCodeWords) :
    ∃ b ∈ c.blocks.toList, b.oldStart ≤ word ∧ word < b.oldStart+b.words := by
  exact chain_covers _ _ _ _ _ word
    (partitions_facts c (check_partitions old new c checked)).1 (by omega) inside

theorem checked_new_cover (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (word : Nat) (inside : word < c.newCodeWords) :
    ∃ b ∈ c.blocks.toList, b.newStart ≤ word ∧ word < b.newStart+b.newWords := by
  obtain ⟨_, _, _, perm, newChain⟩ :=
    partitions_facts c (check_partitions old new c checked)
  obtain ⟨b, member, lo, hi⟩ := chain_covers _ _ _ _ _ word newChain (by omega) inside
  exact ⟨b, (physical_members c perm b).mp member, lo, hi⟩

theorem relocate_word (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (b : Block) (member : b ∈ c.blocks.toList)
    (word : Nat) (lo : b.oldStart ≤ word) (hi : word < b.oldStart+b.words) :
    c.relocate (4*word) = some (4*(b.newStart+(word-b.oldStart))) := by
  have oldChain := (partitions_facts c (check_partitions old new c checked)).1
  have bound := (checked_block_bounds old new c checked b member).2.1
  have found : c.blocks.find? (fun d => d.oldStart ≤ word && word < d.oldStart+d.words) = some b := by
    cases hf : c.blocks.find? (fun d => d.oldStart ≤ word && word < d.oldStart+d.words) with
    | none =>
      have no := Array.find?_eq_none.mp hf b (Array.mem_toList_iff.mp member)
      simp [lo, hi] at no
    | some d =>
      have hd := Array.find?_some hf
      simp only [Bool.and_eq_true, decide_eq_true_eq] at hd
      have eq := chain_unique _ _ _ _ _ word oldChain b d member
        (Array.mem_toList_iff.mpr (Array.mem_of_find?_eq_some hf)) lo hi hd.1 hd.2
      simp [eq]
  have inside : 4*word < 4*c.oldCodeWords := by omega
  have aligned : 4*word % 4 = 0 := by omega
  have quotient : 4*word / 4 = word := by omega
  simp [Certificate.relocate, inside, aligned, quotient, found]

/-- A deleted last instruction maps to a boundary, possibly the code end.
Strict range is valid for retained coordinates; deletion is a stuttering step. -/
theorem relocate_word_range (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (b : Block) (member : b ∈ c.blocks.toList)
    (word : Nat) (lo : b.oldStart ≤ word) (hi : word < b.oldStart+b.words) :
    b.newStart+(word-b.oldStart) ≤ c.newCodeWords ∧
    (word-b.oldStart < b.newWords → b.newStart+(word-b.oldStart) < c.newCodeWords) := by
  have bound := (checked_block_bounds old new c checked b member).2.2
  have size : b.words-1 ≤ b.newWords := by
    cases h : b.edit <;> simp [Block.newWords, h] <;> omega
  constructor <;> omega

theorem relocate_suffix (c : Certificate) (offset : Nat) :
    c.relocate (4*c.oldCodeWords+offset) = some (4*c.newCodeWords+offset) := by
  simp [Certificate.relocate, Nat.not_lt.mpr (Nat.le_add_right _ _)]

end Layout
