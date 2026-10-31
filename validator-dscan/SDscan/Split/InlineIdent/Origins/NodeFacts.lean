import SDscan.Split.InlineIdent.Origins.Checked
import SDscan.Split.InlineIdent.Origins.Entails

/-! [inferred] Logical consequences of each independently checked graph row.
-- @ref LLP 0002.003#34-producers — finite checks supply graph edges, never execution premises.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

structure OriginNodeFacts (number : Nat) (facts : OriginState) : Prop where
  indexBound : (originRow number).index < 4359
  edges : (originRow number).next.map (fun next => ((originRow next).context,(originRow next).index)) =
    originNext (originRow number).context (originRow number).index
  childBound : ∀ next ∈ (originRow number).next, next < 4938
  valid : originStateValid facts = true
  returnCheck : originReturnCheck (originRow number) facts = true
  transfer : ∀ edge, edge < (originRow number).next.length →
    originEdgePossible (SShape.Certificate.target (originRow number).index) (edge == 1)
      (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts) = true →
    ∃ nextFacts, originState ((originRow number).next[edge]!) = some nextFacts ∧
      originStateEntails
        (originEdge (SShape.Certificate.target (originRow number).index) (edge == 1)
          (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts)) nextFacts = true

theorem origin_node_facts (number : Nat) (bound : number < 4938) (facts : OriginState)
    (atNode : originState number = some facts) : OriginNodeFacts number facts := by
  have checked := origin_checked number bound
  simp only [originCheck,atNode,Bool.and_eq_true] at checked
  obtain ⟨⟨⟨index,edges⟩,children⟩,⟨⟨valid,returned⟩,transfers⟩⟩ := checked
  refine ⟨of_decide_eq_true index,of_decide_eq_true edges,?_,valid,returned,?_⟩
  · intro next member
    exact of_decide_eq_true (List.all_eq_true.mp children next member)
  · intro edge within possible
    have transfer := List.all_eq_true.mp transfers edge (List.mem_range.mpr within)
    simp only [possible,↓reduceIte] at transfer
    change (match originState ((originRow number).next[edge]!) with
      | none => false
      | some next => originStateEntails
        (originEdge (SShape.Certificate.target (originRow number).index) (edge == 1)
          (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts)) next) = true at transfer
    have accepted : ∀ candidate : Option OriginState,
        (match candidate with
         | none => false
         | some next => originStateEntails
           (originEdge (SShape.Certificate.target (originRow number).index) (edge == 1)
             (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts)) next) = true →
        ∃ next, candidate = some next ∧ originStateEntails
           (originEdge (SShape.Certificate.target (originRow number).index) (edge == 1)
             (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts)) next = true := by
      intro candidate ok
      cases candidate with
      | none => contradiction
      | some next => exact ⟨next,rfl,ok⟩
    exact accepted _ transfer

theorem origin_node_homes_valid (number : Nat) (facts : OriginState) (node : OriginNodeFacts number facts) :
    ∀ home information, (home,information) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904 := by
  have valid := node.valid
  simp only [originStateValid,Bool.and_eq_true] at valid
  intro home information member
  exact of_decide_eq_true (List.all_eq_true.mp valid.1.2 (home,information) member)

#print axioms origin_node_facts
end SDscan.Split.InlineIdent
