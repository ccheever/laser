import SDscan.Split.InlineIdent.Origins.Domain

/-! [inferred] Logical interpretation of the finite origin facts.
-- @ref LLP 0002.003#34-producers — a proposed abstract value has an ordinary propositional meaning.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

deriving instance ReflBEq, LawfulBEq for OriginAtom

theorem origin_unknown_holds (a : EntryInput) (host value : Addr) :
    OriginFact.Holds a host originUnknown value := by
  simp [OriginFact.Holds,originUnknown]

theorem origin_literal_holds (a : EntryInput) (host : Addr) (value : Nat)
    (small : value < 2^64) : OriginFact.Holds a host (originLiteral value) (BitVec.ofNat 64 value) := by
  have numeric : (BitVec.ofNat 64 value).toNat = value := by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
  refine ⟨?_,?_,?_,?_⟩
  · intro atom same
    simp only [originLiteral,Option.some.injEq] at same
    subst atom
    rfl
  · simpa only [originLiteral,numeric] using Nat.le_refl value
  · intro upper same
    simp only [originLiteral,Option.some.injEq] at same
    subst upper
    omega
  · intro upper same
    dsimp only [originLiteral] at same
    split at same
    · cases same
      rw [numeric]
      omega
    · contradiction

theorem origin_atom_holds (a : EntryInput) (host : Addr) (atom : OriginAtom) :
    OriginFact.Holds a host (originAtom atom) (atom.value a host) := by
  refine ⟨?_,Nat.zero_le _,?_,?_⟩
  · intro other same
    simp only [originAtom,Option.some.injEq] at same
    subst other
    rfl
  · intros; contradiction
  · intro upper same
    simp only [originAtom] at same
    split at same
    · rename_i equal
      have atomEq : atom = .size := eq_of_beq equal
      subst atom
      cases same
      simp only [OriginAtom.value,BitVec.toNat_ofNat]
      have bound := Nat.mod_le a.n (2^64)
      omega
    · contradiction

def originEntails (strong weak : OriginFact) : Bool :=
  (match weak.exact with | none => true | some atom => strong.exact == some atom) &&
  decide (weak.lower ≤ strong.lower) &&
  (match weak.upper with
   | none => true
   | some upper => match strong.upper with | none => false | some lower => decide (lower ≤ upper)) &&
  (match weak.nUpper with
   | none => true
   | some upper => match strong.nUpper with | none => false | some lower => decide (lower ≤ upper))

theorem origin_entails_sound (a : EntryInput) (host value : Addr) (strong weak : OriginFact)
    (checked : originEntails strong weak = true) (holds : strong.Holds a host value) :
    weak.Holds a host value := by
  simp only [originEntails,Bool.and_eq_true] at checked
  obtain ⟨⟨⟨exactCheck,lowerCheck⟩,upperCheck⟩,nCheck⟩ := checked
  refine ⟨?_,?_,?_,?_⟩
  · intro atom same
    rw [same] at exactCheck
    exact holds.1 atom (eq_of_beq exactCheck)
  · exact Nat.le_trans (of_decide_eq_true lowerCheck) holds.2.1
  · intro upper same
    rw [same] at upperCheck
    cases fact : strong.upper with
    | none => simp only [fact] at upperCheck; contradiction
    | some lower =>
      rw [fact] at upperCheck
      exact Nat.le_trans (holds.2.2.1 lower fact) (of_decide_eq_true upperCheck)
  · intro upper same
    rw [same] at nCheck
    cases fact : strong.nUpper with
    | none => simp only [fact] at nCheck; contradiction
    | some lower =>
      rw [fact] at nCheck
      have bound := holds.2.2.2 lower fact
      have order : lower ≤ upper := of_decide_eq_true nCheck
      omega

theorem origin_join_left (a : EntryInput) (host value : Addr) (left right : OriginFact)
    (holds : left.Holds a host value) : (originJoinFact left right).Holds a host value := by
  refine ⟨?_,Nat.le_trans (Nat.min_le_left ..) holds.2.1,?_,?_⟩
  · intro atom same
    dsimp only [originJoinFact] at same
    split at same
    · exact holds.1 atom same
    · contradiction
  · intro upper same
    dsimp only [originJoinFact,originOptionalMax] at same
    split at same
    · rename_i lhs rhs leftEq rightEq
      cases same
      exact Nat.le_trans (holds.2.2.1 lhs leftEq) (Nat.le_max_left ..)
    · contradiction
  · intro upper same
    dsimp only [originJoinFact,originOptionalMax] at same
    split at same
    · rename_i lhs rhs leftEq rightEq
      cases same
      have bound := holds.2.2.2 lhs leftEq
      have order : lhs ≤ max lhs rhs := Int.le_max_left ..
      omega
    · contradiction

theorem origin_join_comm (left right : OriginFact) : originJoinFact left right = originJoinFact right left := by
  cases left with
  | mk le ll lu ln =>
    cases right with
    | mk re rl ru rn =>
      simp only [originJoinFact]
      congr 1
      · by_cases same : le = re
        · simp [same]
        · simp [same,Ne.symm same]
      · exact Nat.min_comm ..
      · cases lu <;> cases ru <;> simp [originOptionalMax,Nat.max_comm]
      · cases ln <;> cases rn <;> simp [originOptionalMax,Int.max_comm]

theorem origin_join_right (a : EntryInput) (host value : Addr) (left right : OriginFact)
    (holds : right.Holds a host value) : (originJoinFact left right).Holds a host value := by
  rw [origin_join_comm]
  exact origin_join_left a host value right left holds

#print axioms origin_entails_sound
end SDscan.Split.InlineIdent
