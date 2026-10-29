import STune.Split.Control.Entry

/-!
[inferred] The host return lies outside every code coordinate. Actual source
PCs identify the next typed instruction and its frozen target projection.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect actual trace heads to the checked image map.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem host_not_index (run : Run) (index : Nat) (bound : index < 6027)
    (position : host run = run.a.imageBase+BitVec.ofNat 64 (4*index)) : False := by
  have entry := Reference.artifact run.a run.target run.entry
  have nowrap : run.a.imageBase.toNat+4*SClean.cleanImage.words.length ≤ 2^64 := by
    rw [←entry.extent]
    exact entry.noWrap
  have code := Word.codePC_index lexerS3 SClean.cleanImage run.a SClean.clean_placement entry.aligned nowrap index
    (by rw [SClean.DecodeFacts.instruction_count]; exact bound)
  rw [←position] at code
  have inside := code.2.1
  change run.a.imageBase.toNat ≤ (host run).toNat ∧ (host run).toNat < run.a.imageBase.toNat+4*SClean.cleanImage.words.length at inside
  rw [Reference.extent_equal,host_initial] at inside
  exact run.entry.returnOutside inside

theorem source_current (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (index : Nat) (bound : index < 6027) (pc : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (instruction : Instr)
    (located : ∃ j, j < SClean.cleanImage.intentions.length ∧ SClean.cleanImage.intentions[j]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*j)) : instruction = Certificate.source index := by
  obtain ⟨j,within,word,position⟩ := located
  rw [SClean.DecodeFacts.instruction_count] at within
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [heap.sourceEntry]; rfl
  rw [base,pc] at position
  have encoded : BitVec.ofNat 64 (4*index) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*index < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*j < 2^64 by omega)] at numeric
  have equal : j = index := by omega
  subst j
  have lookup := Lookup.source index bound
  rw [word] at lookup
  exact lookup.symm

theorem host_unlocated (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (pc : source.machine.pc = host run) (instruction : Instr)
    (located : ∃ j, j < SClean.cleanImage.intentions.length ∧ SClean.cleanImage.intentions[j]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*j)) : False := by
  obtain ⟨index,bound,_word,position⟩ := located
  rw [SClean.DecodeFacts.instruction_count] at bound
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [heap.sourceEntry]; rfl
  rw [base,pc] at position
  exact host_not_index run index bound position

theorem project_head (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (rest : List Instr) :
    project (Certificate.source cursor.index::rest) source = (selected cursor.index).toList ++
      project rest (Word.exec (Certificate.source cursor.index) source) := by
  have index : sourceIndex source = cursor.index := sourceIndex_of_pc source cursor.index cursor.bounds.2.2 (by
    have base : source.entry.input.imageBase = run.a.imageBase := by rw [invariant.heap.sourceEntry]; rfl
    rw [base]
    exact invariant.pcs.1)
  rw [project,index]
  cases kept : Certificate.kept cursor.index <;> simp only [selected,kept,Bool.false_eq_true,↓reduceIte,
    Option.toList_none,Option.toList_some,List.nil_append,List.cons_append]

theorem selected_at (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) : Word.Located tunedImage (selected cursor.index).toList target := by
  apply selected_located cursor.index cursor.bounds.2.2 target
  have base : target.entry.input.imageBase = run.a.imageBase := by
    rw [invariant.heap.targetEntry,run.entry.canonical]
    rfl
  rw [base]
  exact invariant.pcs.2

end STune.Split.Control
