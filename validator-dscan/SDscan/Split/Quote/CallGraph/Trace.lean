import SDscan.Split.Quote.CallGraph.Transfer
import SDscan.Split.Quote.CallGraph.Children

/-! [inferred] Follow checked call contexts along actual safe source
prefixes. The generic induction can carry additional numeric facts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — recover source context without assuming a previous-row proof.
-/
namespace SDscan.Split.Quote.CallGraph
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Indexed (run : Run 2) (property : Nat → FragmentV1Machine.State → Prop) (state : FragmentV1Machine.State) : Prop :=
  ∃ id, id < nodeCount ∧ state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(node id).index) ∧
    (∃ facts, (node id).before = some facts ∧ Meaning run facts state) ∧ property id state

def Invariant (run : Run 2) (property : Nat → FragmentV1Machine.State → Prop) (state : FragmentV1Machine.State) : Prop :=
  state.machine.pc = run.target.entry.machine.x 30 ∨ Indexed run property state

theorem advance (run : Run 2) (stores : LinkStoreInvariant run) (id : Nat) (bound : id < nodeCount)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(node id).index))
    (safe : Word.Safe [Dead.code (node id).index] state) (facts : Abs)
    (known : (node id).before = some facts) (before : Meaning run facts state) :
    (Word.exec (Dead.code (node id).index) state).machine.pc = run.target.entry.machine.x 30 ∨
      ∃ child, child ∈ (node id).next ∧ child < nodeCount ∧
        (Word.exec (Dead.code (node id).index) state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(node child).index) ∧
        ∃ wanted, (node child).before = some wanted ∧ Meaning run wanted (Word.exec (Dead.code (node id).index) state) := by
  obtain ⟨ib,other,same,bounded⟩ := before_exists id bound
  have equal : other = facts := Option.some.inj (same.symm.trans known)
  subst other
  have meaning := transfer_sound run stores facts state (node id).index reached ib pc safe bounded before
  by_cases ret : registerBranch (Dead.code (node id).index) = true
  · have actual := (origin_point (node id).index ib).2.2 ret
    rcases return_children id bound facts known actual with host | ⟨j,tagged,context,covered⟩
    · exact Or.inl (by rw [actual]; exact before.lr .host host)
    · obtain ⟨child,member,cb,index,_context,wanted,wantedAt,entails⟩ := child_sound (node id) (transfer (node id).index facts) j context covered
      refine Or.inr ⟨child,member,cb,?_,wanted,wantedAt,entails_sound run _ _ _ entails meaning⟩
      rw [index,actual]
      exact before.lr (.point j) tagged
  · obtain ⟨j,edge,nextPC⟩ := direct_flow (node id).index state.machine run.a.imageBase pc (Bool.eq_false_of_ne_true ret) (origin_point (node id).index ib).1
    obtain ⟨context,covered⟩ := ordinary_children id bound facts known (Bool.eq_false_of_ne_true ret) j edge
    obtain ⟨child,member,cb,index,_context,wanted,wantedAt,entails⟩ := child_sound (node id) (transfer (node id).index facts) j context covered
    exact Or.inr ⟨child,member,cb,by rw [index]; exact nextPC,wanted,wantedAt,entails_sound run _ _ _ entails meaning⟩

theorem graph_induction (run : Run 2) (stores : LinkStoreInvariant run)
    (property : Nat → FragmentV1Machine.State → Prop) (initialProperty : property 0 (sourceInitial run))
    (step : ∀ state id child, SourceReachable run state → id < nodeCount → child < nodeCount →
      child ∈ (node id).next → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(node id).index) →
      Word.Safe [Dead.code (node id).index] state → property id state →
      property child (Word.exec (Dead.code (node id).index) state)) :
    ∀ state, SourceReachable run state → Invariant run property state := by
  apply source_reachable_induction run (Invariant run property) ?_ ?_
  · refine Or.inr ⟨0,by rw [count]; decide,?_,?_,initialProperty⟩
    · rw [initial_node.1]
      exact (SDscan.Split.Quote.initial_context run).sourcePC
    · exact ⟨initial,initial_node.2,initial_meaning run⟩
  · intro state i reached ib pc safe before
    rcases before with host | ⟨id,bound,index,⟨facts,known,meaning⟩,extra⟩
    · have outside := source_point_outside run state (reached.entry run state) i (by simpa [sourceImage] using ib)
      have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
      rw [input] at outside
      exact False.elim (outside (pc.symm.trans host))
    · have same : (node id).index = i := source_pc_injective _ _ _ (before_exists id bound).1 ib (index.symm.trans pc)
      subst i
      rcases advance run stores id bound state reached index safe facts known meaning with host | ⟨child,member,cb,nextPC,wanted,wantedAt,after⟩
      · exact Or.inl host
      · exact Or.inr ⟨child,cb,nextPC,⟨wanted,wantedAt,after⟩,step state id child reached bound cb member index safe extra⟩

theorem source_context (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : Invariant run (fun _ _ => True) state :=
  graph_induction run stores (fun _ _ => True) trivial (by intros; trivial) state reached

#print axioms graph_induction
#print axioms source_context
end SDscan.Split.Quote.CallGraph
