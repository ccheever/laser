import SDscan.Split.InlineIdent.Origins.Route

/-! [inferred] Interpret a selected checked successor on the actual post-state.
-- @ref LLP 0002.003#34-producers — graph connectivity and semantic weakening share one child state.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_child_member_holds (a : EntryInput) (host : Addr) (number : Nat) (facts : OriginState)
    (node : OriginNodeFacts number facts) (s : FragmentV1Machine.State)
    (afterHolds : (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts).Holds
      a host (Word.exec (SShape.Certificate.target (originRow number).index) s))
    (nextContext : List Nat) (nextIndex : Nat)
    (choice : (originNextFor (originRow number).context (originRow number).index
      (SShape.Certificate.target (originRow number).index))[
        originChooseEdge (SShape.Certificate.target (originRow number).index) s.machine]? = some (nextContext,nextIndex)) :
    ∃ child nextFacts, child ∈ (originRow number).next ∧ child < 4938 ∧ originState child = some nextFacts ∧
      nextFacts.Holds a host (Word.exec (SShape.Certificate.target (originRow number).index) s) ∧
      (originRow child).context = nextContext ∧ (originRow child).index = nextIndex := by
  let edge := originChooseEdge (SShape.Certificate.target (originRow number).index) s.machine
  let project := fun child => ((originRow child).context,(originRow child).index)
  have mapped : ((originRow number).next.map project)[edge]? = some (nextContext,nextIndex) := by
    rw [node.edges,origin_next_for]
    exact choice
  rw [List.getElem?_map] at mapped
  cases found : (originRow number).next[edge]? with
  | none => simp [found] at mapped
  | some child =>
    have same : project child = (nextContext,nextIndex) := by
      simpa only [found,Option.map_some,Option.some.injEq] using mapped
    have within : edge < (originRow number).next.length := (List.getElem?_eq_some_iff.mp found).1
    have member : child ∈ (originRow number).next := List.mem_of_getElem? found
    have exactChild : (originRow number).next[edge]! = child := by
      simp only [List.getElem!_eq_getElem?_getD,found,Option.getD_some]
    have semantic := origin_edge_after a host
      (originTransfer (originRow number).index (SShape.Certificate.target (originRow number).index) facts)
      (SShape.Certificate.target (originRow number).index) s afterHolds
    obtain ⟨nextFacts,atChild,entails⟩ := node.transfer edge within semantic.2
    rw [exactChild] at atChild
    refine ⟨child,nextFacts,member,node.childBound child member,atChild,?_,congrArg Prod.fst same,congrArg Prod.snd same⟩
    exact origin_state_entails_sound a host _ nextFacts _ semantic.1 entails

#print axioms origin_child_member_holds
end SDscan.Split.InlineIdent
