import Layout.Dscan.SliceT.Static
import SDscan.Split.Line.WordGet

/-! [observed] The four original frozen evaluation checks, now justified by
kernel chunk certificates bound to the actual image list.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — distinguish kernel checking from evaluation evidence.
-/
namespace Layout.Dscan.SliceT
open Validator Arm64 Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem pair_word (pair : BitVec 32 × Nat) (member : pair ∈ TypingChecks.decodedWords) :
    pair.2 < 4423 ∧ pair.1 = SDscan.WordTransport.wordAt 4 pair.2 := by
  obtain ⟨raw,word⟩ := pair
  have indexed := List.mem_zipIdx' member
  have bound : word < 4423 := by
    have h := indexed.1
    simp only [List.length_take] at h
    omega
  refine ⟨bound,?_⟩
  have same : raw = oldImage.words[word]! := by
    have actual := indexed.2
    simpa only [List.getElem_take,getElem!_pos oldImage.words word
      (by change word < (SDscan.imageAt 4).words.length; rw [SDscan.word_count]; omega)] using actual
  exact same.trans (SDscan.Split.Line.word_getter 4 word (by omega))

def adrPair (pair : BitVec 32 × Nat) : Bool :=
  match decode pair.1 with
  | some (.adr page rd off) => decide (pair.2 = 2337 ∧ page = false ∧ rd = 1 ∧ off = 14760)
  | _ => true

def continuationPair (pair : BitVec 32 × Nat) : Bool :=
  match decode pair.1 with
  | some (.branch true _) => decide (pair.2+1 ≠ 2338 ∧ pair.2+1 ≠ 2339 ∧ pair.2+1 ≠ 2340)
  | _ => true

def linkPair (pair : BitVec 32 × Nat) : Bool :=
  match decode pair.1 with
  | some i => TypingChecks.linkWriteCheck i
  | none => true

def RowEvidence (pair : BitVec 32 × Nat) : Prop :=
  TypingChecks.localCheck pair = true ∧ adrPair pair = true ∧
  TypingChecks.predecessorCheck pair = true ∧ continuationPair pair = true ∧ linkPair pair = true

theorem row_evidence (raw : BitVec 32) (word : Nat)
    (accepted : (match decode raw with
      | none => true
      | some i => TypingChecks.localCheck (raw,word) && adrCheck word i &&
          TypingChecks.predecessorCheck (raw,word) && continuationCheck word i &&
          TypingChecks.linkWriteCheck i && baseCheck word i) = true) :
    RowEvidence (raw,word) := by
  unfold RowEvidence
  cases decoded : decode raw with
  | none =>
    refine ⟨?_,?_,?_,?_,?_⟩
    · unfold TypingChecks.localCheck; rw [decoded]
    · unfold adrPair; rw [decoded]
    · unfold TypingChecks.predecessorCheck; rw [decoded]
    · unfold continuationPair; rw [decoded]
    · unfold linkPair; rw [decoded]
  | some i =>
    simp only [decoded,Bool.and_eq_true] at accepted
    refine ⟨accepted.1.1.1.1.1,?_,accepted.1.1.1.2,?_,?_⟩
    · unfold adrPair
      rw [decoded]
      have adr := accepted.1.1.1.1.2
      cases i <;> first | rfl | exact adr
    · unfold continuationPair
      rw [decoded]
      have continuation := accepted.1.1.2
      cases i <;> try rfl
      case branch link off => cases link <;> first | rfl | exact continuation
    · exact (show linkPair (raw,word) = true from by
        unfold linkPair; rw [decoded]; exact accepted.1.2)

theorem pair_evidence (pair : BitVec 32 × Nat) (member : pair ∈ TypingChecks.decodedWords) :
    RowEvidence pair := by
  obtain ⟨bound,pin⟩ := pair_word pair member
  obtain ⟨raw,word⟩ := pair
  change raw = SDscan.WordTransport.wordAt 4 word at pin
  change word < 4423 at bound
  subst raw
  exact row_evidence _ word (checked word bound)

theorem original_local_forms : TypingChecks.local_forms = true := by
  apply List.all_eq_true.mpr
  intro pair member
  exact (pair_evidence pair member).1

theorem original_only_adr : TypingChecks.only_adr = true := by
  apply List.all_eq_true.mpr
  intro pair member
  obtain ⟨raw,word⟩ := pair
  exact (pair_evidence (raw,word) member).2.1

theorem original_critical_predecessors : TypingChecks.critical_predecessors = true := by
  apply Bool.and_eq_true_iff.mpr
  constructor
  · apply List.all_eq_true.mpr
    intro pair member
    exact (pair_evidence pair member).2.2.1
  · apply List.all_eq_true.mpr
    intro pair member
    obtain ⟨raw,word⟩ := pair
    exact (pair_evidence (raw,word) member).2.2.2.1

theorem original_link_writers : TypingChecks.link_writers = true := by
  apply List.all_eq_true.mpr
  intro pair member
  obtain ⟨raw,word⟩ := pair
  exact (pair_evidence (raw,word) member).2.2.2.2

#print axioms original_local_forms
#print axioms original_only_adr
#print axioms original_critical_predecessors
#print axioms original_link_writers
end Layout.Dscan.SliceT
