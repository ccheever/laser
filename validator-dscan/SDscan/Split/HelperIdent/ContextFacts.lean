import SDscan.Split.HelperIdent.StatePair

/-! [inferred] Logical liveness and CFG interfaces to the checked contextual
proposal. Macro outputs still require independent execution proofs.
-- @ref LLP 0002.003#34-producers — interpret finite dataflow checks without adding semantic premises.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

structure Facts (index : Nat) : Prop where
  liveBound : ∀ q ∈ (row index).live, q < 31 ∨ q = 32
  homesPrivate : ∀ q ∈ (row index).homes, q ∈ privateHomes
  usesLive : ∀ q ∈ uses index, q ∈ (row index).live
  homeUsesLive : ∀ q ∈ homeUses index, q ∈ (row index).homes
  ordinary : (if gate index || atCall index then true else ordinaryForm index) = true
  nextEq : (row index).next = next index
  edges : ∀ point ∈ (row index).next, point < 4359 ∧ (row point).reachable = true ∧ carry index point = true
  terminal : (if (row index).next.isEmpty then exitLive.all (row index).live.contains else true) = true
  atOutput : (if atCall index then (row (index+1)).live.all (fun q => !atClobbers.contains q) &&
      (row (index+1)).homes.all (fun offset => offset == 2288) else true) = true
  gateOutput : (if gate index then [2195,2245].all (fun point => (row point).homes.isEmpty &&
      (row point).live.all (fun q => decide (q = 6 ∨ q = 29 ∨ q = 9 ∨ q = 10 ∨ q = 11 ∨ q = 12 ∨ q = 13 ∨
        q = 14 ∨ q = 15 ∨ (19 ≤ q ∧ q < 29)))) else true) = true

theorem facts (index : Nat) (bound : index < 4359) (reached : (row index).reachable = true) : Facts index := by
  have h := checked index bound
  simp only [check,reached,Bool.not_true,Bool.false_or,Bool.and_eq_true,decide_eq_true_eq,List.all_eq_true] at h
  refine ⟨?_,?_,?_,?_,h.1.1.1.1.1.2,h.1.1.1.1.2,?_,h.1.1.2,h.1.2,h.2⟩
  · exact h.1.1.1.1.1.1.1.1.1
  · simpa only [List.contains_iff_mem] using h.1.1.1.1.1.1.1.1.2
  · simpa only [List.contains_iff_mem] using h.1.1.1.1.1.1.1.2
  · simpa only [List.contains_iff_mem] using h.1.1.1.1.1.1.2
  · intro point member
    have edge := h.1.1.1.2 point member
    exact ⟨edge.1.1,edge.1.2,edge.2⟩

theorem carried_live (index point : Nat) (f : Facts index) (successor : point ∈ (row index).next)
    (q : Nat) (member : q ∈ (row point).live) (notDefined : q ∉ definitions index) : q ∈ (row index).live := by
  have checked := (f.edges point successor).2.2
  simp only [carry,Bool.and_eq_true,List.all_eq_true] at checked
  have item := checked.1 q member
  simpa only [Bool.or_eq_true,List.contains_iff_mem,notDefined,false_or] using item

theorem carried_home (index point : Nat) (f : Facts index) (successor : point ∈ (row index).next)
    (q : Nat) (member : q ∈ (row point).homes) (notDefined : q ∉ homeDefinitions index) : q ∈ (row index).homes := by
  have checked := (f.edges point successor).2.2
  simp only [carry,Bool.and_eq_true,List.all_eq_true] at checked
  have item := checked.2 q member
  simpa only [Bool.or_eq_true,List.contains_iff_mem,notDefined,false_or] using item

#print axioms facts
end SDscan.Split.HelperIdent.Contextual
