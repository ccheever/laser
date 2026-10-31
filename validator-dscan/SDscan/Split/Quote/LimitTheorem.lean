import SDscan.Split.Quote.LimitStep
import SDscan.Split.Quote.DerivedEntry

/-! [inferred] Reduce the quote's numeric end bound to the real root line
end and protection of its private home. All scan-line save/reload paths are
included in the checked source induction.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — isolate the root trimming obligation.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem initial_limit_state (run : Run 2) : LimitState run (sourceInitial run) := by
  refine ⟨initial_limit_home run,?_⟩
  intro i inside pc
  have region := of_decide_eq_true (Bool.and_eq_true_iff.mp inside).1
  have same : 0 = i := source_pc_injective _ 0 i (by decide) (by omega) ((initial_context run).sourcePC.symm.trans pc)
  omega

theorem source_limit_state (run : Run 2) (flow : SourceFlowInvariant run) (stores : EndStoreInvariant run)
    (rootLimit : RootLimitInvariant run) (state : FragmentV1Machine.State) (reached : SourceReachable run state) :
    LimitState run state := by
  apply source_reachable_induction run (LimitState run) (initial_limit_state run) ?_ state reached
  intro state i reached bound pc safe before
  exact ⟨limit_home_step run stores rootLimit state i reached bound pc before,
    limit_known_step run flow state i reached bound pc safe before⟩

theorem source_quote_limit_of_root (run : Run 2) (flow : SourceFlowInvariant run) (stores : EndStoreInvariant run)
    (rootLimit : RootLimitInvariant run) : QuoteLimitInvariant run := by
  intro state reached pc
  exact (source_limit_state run flow stores rootLimit state reached).known 3669 limit_quote pc

def numericProtectedHomes : List Nat := protectedHomes++[0x43c0]
def QuoteStoreInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameStore (Dead.code i) = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames numericProtectedHomes address bytes

theorem quote_store_protected (run : Run 2) (stores : QuoteStoreInvariant run) : ProtectedStoreInvariant run := by
  intro state i reached bound pc direct address bytes stored
  exact scope_mono _ numericProtectedHomes protectedHomes _ _ (stores state i reached bound pc direct address bytes stored)
    (by intro offset member; exact List.mem_append_left _ member)

theorem quote_store_end (run : Run 2) (stores : QuoteStoreInvariant run) : EndStoreInvariant run := by
  intro state i reached bound pc direct address bytes stored
  exact scope_mono _ numericProtectedHomes [0x43c0] _ _ (stores state i reached bound pc direct address bytes stored)
    (by intro offset member; exact List.mem_append_right _ member)

theorem quoteRow_of_root_invariants (reads : ∀ run : Run 2, IndirectReadInvariant run)
    (stores : ∀ run : Run 2, QuoteStoreInvariant run) (rootLimit : ∀ run : Run 2, RootLimitInvariant run) : QuoteRow := by
  apply quoteRow_of_source_invariants reads (fun run => quote_store_protected run (stores run))
  intro run
  exact source_quote_limit_of_root run
    (source_flow_of_returns run (source_returns_of_stores run (protected_link_stores run (quote_store_protected run (stores run)))))
    (quote_store_end run (stores run)) (rootLimit run)

#print axioms source_quote_limit_of_root
#print axioms quoteRow_of_root_invariants
end SDscan.Split.Quote
