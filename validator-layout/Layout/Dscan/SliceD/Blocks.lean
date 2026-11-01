import Layout.Dscan.Slices

/-! [inferred] D consumes B's nonopaque block witness and its local successor
facts, including an inserted ordinary terminator's administrative jump.
-- @ref LLP 0002.003#34-producers — only the holes-aware checker supplies block acceptance.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000

theorem data_ordinary (i : Instr) (kind : stepClass i = .data) : ordinary i = true := by
  cases i <;> simp_all only [stepClass,ordinary,reduceCtorEq]
  rename_i link off
  cases link <;> contradiction

theorem instruction_data (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (i : Instr) (kind : stepClass i = .data)
    (decoded : old[o]?.bind decode = some i) (checked : instruction c old new o n = true) :
    new[n]?.bind decode = some i := by
  cases ho : old[o]? with
  | none => simp [ho] at decoded
  | some a =>
    have da : decode a = some i := by simpa [ho] using decoded
    unfold Layout.instruction at checked
    cases hn : new[n]? with
    | none => simp only [ho,hn,Bool.false_eq_true] at checked
    | some b =>
      cases dj : decode b with
      | none =>
        have ordinary := data_ordinary i kind
        cases i <;> first
          | exact False.elim (Bool.noConfusion ordinary)
          | (have impossible : false = true := by simpa only [ho,hn,da,dj] using checked
             exact False.elim (Bool.noConfusion impossible))
      | some j =>
        have same : a = b := by
          have ordinary := data_ordinary i kind
          cases i <;> first
            | exact False.elim (Bool.noConfusion ordinary)
            | (apply beq_iff_eq.mp
               simpa only [ho,hn,da,dj,Layout.ordinary,Bool.true_and] using checked)
        simpa only [hn,Option.bind_some,←same] using da

theorem body_instruction (c : Candidate) (b : Block) (facts : BlockFacts c b)
    (k : Nat) (inside : k+1 < b.words) :
    instruction c.map oldWords c.words (b.oldStart+k) (b.newStart+k) = true := by
  have accepted := (Bool.and_eq_true_iff.mp facts.checked).1
  have row := List.all_eq_true.mp accepted k (List.mem_range.mpr (by omega))
  split at row <;> simp_all only [Bool.and_eq_true,Bool.false_eq_true]

theorem data_no_complement (c : Candidate) (o n : Nat) (i : Instr)
    (kind : stepClass i = .data) (decoded : oldWords[o]?.bind decode = some i) :
    complement c.map oldWords c.words o n = false := by
  unfold complement
  rw [decoded]
  have ordinary := data_ordinary i kind
  cases i <;> first | rfl | exact False.elim (Bool.noConfusion ordinary)

def DataNext (c : Candidate) (b : Block) (k : Nat) : Prop :=
  c.map.relocate (4*(b.oldStart+k+1)) = some (4*(b.newStart+k+1)) ∨
  (k+1 = b.words ∧ b.edit = .insertJump ∧ ∃ dst,
    c.map.relocate (4*(b.oldStart+k+1)) = some dst ∧ jumpTo c.words (b.newStart+k+1) dst = true)

theorem data_block (c : Candidate) (b : Block) (facts : BlockFacts c b) (k : Nat)
    (inside : k < b.words) (i : Instr) (kind : stepClass i = .data)
    (decoded : oldWords[b.oldStart+k]?.bind decode = some i) :
    c.words[b.newStart+k]?.bind decode = some i ∧ b.newStart+k < c.map.newCodeWords ∧ DataNext c b k := by
  by_cases body : k+1 < b.words
  · have retained : k < b.newWords := by cases edit : b.edit <;> simp [Block.newWords,edit] <;> omega
    exact ⟨instruction_data _ _ _ _ _ i kind decoded (body_instruction c b facts k body),
      by have := facts.newBound; omega,Or.inl (facts.bodyNext k body)⟩
  · have last : k = b.words-1 := by omega
    have oldAt : b.oldStart+k = b.oldStart+b.words-1 := by omega
    have newAt : b.newStart+k = b.newStart+b.words-1 := by omega
    rw [oldAt] at decoded
    cases edit : b.edit with
    | deleteJump =>
      obtain ⟨off,oldDecode,_,_⟩ := facts.deleted edit
      have equal := Option.some.inj (oldDecode.symm.trans decoded)
      rw [←equal] at kind
      contradiction
    | complement =>
      have no := data_no_complement c (b.oldStart+b.words-1) (b.newStart+b.words-1) i kind decoded
      rw [facts.complemented edit] at no
      contradiction
    | unchanged =>
      obtain ⟨accepted,fall⟩ := facts.unchanged edit
      have fallthroughChecked : fallthrough c.map (b.oldStart+b.words) (b.newStart+b.words) = true := by
        have h := fall i decoded
        have ordinary := data_ordinary i kind
        cases i <;> first | exact h | exact False.elim (Bool.noConfusion ordinary)
      have mapped := (Bool.and_eq_true_iff.mp fallthroughChecked).2
      have range := facts.newBound
      simp only [Block.newWords,edit] at range
      refine ⟨?_,by omega,Or.inl ?_⟩
      · rw [newAt]
        exact instruction_data _ _ _ _ _ i kind decoded accepted
      · simpa only [fallthrough,Bool.and_eq_true,beq_iff_eq,
          show b.oldStart+k+1 = b.oldStart+b.words by omega,
          show b.newStart+k+1 = b.newStart+b.words by omega] using mapped
    | insertJump =>
      obtain ⟨accepted,_,dst,mapped,jump⟩ := facts.inserted edit
      have range := facts.newBound
      simp only [Block.newWords,edit] at range
      refine ⟨?_,by omega,Or.inr ⟨by omega,edit,dst,?_,?_⟩⟩
      · rw [newAt]
        exact instruction_data _ _ _ _ _ i kind decoded accepted
      · simpa only [show b.oldStart+k+1 = b.oldStart+b.words by omega] using mapped
      · simpa only [show b.newStart+k+1 = b.newStart+b.words by omega] using jump

theorem checked_code_bound {c : Candidate} (checked : check c = true) : c.map.newCodeWords ≤ c.words.size := by
  simp only [check,structural,Bool.and_eq_true,beq_iff_eq,decide_eq_true_eq] at checked
  omega

theorem new_codePC {c : Candidate} (checked : check c = true) (e : Entry c)
    (word : Nat) (bound : word < c.map.newCodeWords) :
    CodePC c.artifact.words c.artifact.codeBitmap e.a.imageBase
      (e.a.imageBase+BitVec.ofNat 64 (4*word)) := by
  have wordsBound := checked_code_bound checked
  have nowrap := e.artifact.noWrap
  rw [e.artifact.extent] at nowrap
  change e.a.imageBase.toNat+4*c.words.size ≤ 2^64 at nowrap
  have coordinate := coordinate_toNat e.a.imageBase (4*word) (by omega)
  refine ⟨?_,?_,?_⟩
  · rw [coordinate]
    have aligned := e.artifact.aligned
    omega
  · change e.a.imageBase.toNat ≤ _ ∧ _ < e.a.imageBase.toNat+4*c.words.toList.length
    rw [coordinate,Array.length_toList]
    constructor <;> omega
  · rw [coordinate]
    have index : (e.a.imageBase.toNat+4*word-e.a.imageBase.toNat)/4 = word := by omega
    rw [index]
    change (List.replicate c.map.newCodeWords true ++ List.replicate (c.words.size-c.map.newCodeWords) false)[word]? = some true
    rw [List.getElem?_append_left (by simpa)]
    simp [bound]

#print axioms data_block
#print axioms new_codePC
end Layout.Dscan.SliceD
