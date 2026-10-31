import SDscan.Split.Quote.RootEnd.Metadata

/-! [inferred] Discharge the root x15 bound from the actual bounded trim
result and protection of its live private saved home.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — account for actual caller context when an earlier saved cursor is dead.
-/
namespace SDscan.Split.Quote.RootEnd
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Property (run : Run 2) (id : Nat) (state : FragmentV1Machine.State) : Prop :=
  ∃ f, facts id = some f ∧ Meaning run f state

theorem source_property (run : Run 2) (links : LinkStoreInvariant run) (stores : StoreInvariant run)
    (trimmed : TrimResultInvariant run) (state : FragmentV1Machine.State) (reached : SourceReachable run state) :
    CallGraph.Invariant run (Property run) state := by
  apply CallGraph.graph_induction run links (Property run) ?_ ?_ state reached
  · exact ⟨⟨false,false⟩,initial_facts,by simp [Meaning]⟩
  · intro state id child reached bound childBound member pc safe before
    obtain ⟨f,known,meaning⟩ := before
    obtain ⟨wanted,wantedAt,checked⟩ := child_facts id child bound member f known
    have step := transfer_sound run stores trimmed f state (CallGraph.node id).index reached
      (CallGraph.before_exists id bound).1 pc meaning
    exact ⟨wanted,wantedAt,entails_sound run _ _ _ checked step⟩

theorem root_limit (run : Run 2) (links : LinkStoreInvariant run) (stores : StoreInvariant run)
    (trimmed : TrimResultInvariant run) : RootLimitInvariant run := by
  intro state reached pc
  rcases source_property run links stores trimmed state reached with host | ⟨id,bound,index,_link,f,known,meaning⟩
  · have outside := source_point_outside run state (reached.entry run state) 704 (by decide)
    have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
    rw [input] at outside
    exact False.elim (outside (pc.symm.trans host))
  · have same : (CallGraph.node id).index = 704 := source_pc_injective _ _ _ (CallGraph.before_exists id bound).1 (by decide) (index.symm.trans pc)
    exact meaning.1 (wanted_root id bound f known same)

theorem quoteRow_of_trim_result (reads : ∀ run : Run 2, FramePointer.PublicReadInvariant run)
    (stores : ∀ run : Run 2, FramePointer.PublicStoreInvariant run)
    (rootStores : ∀ run : Run 2, StoreInvariant run)
    (trimmed : ∀ run : Run 2, TrimResultInvariant run) : QuoteRow := by
  apply FramePointer.quoteRow_of_public_invariants reads stores
  intro run
  have links := protected_link_stores run (quote_store_protected run (FramePointer.source_quote_stores run (stores run)))
  exact root_limit run links (rootStores run) (trimmed run)

#print axioms root_limit
#print axioms quoteRow_of_trim_result
end SDscan.Split.Quote.RootEnd
