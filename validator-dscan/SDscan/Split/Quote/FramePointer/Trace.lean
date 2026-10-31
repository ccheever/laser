import SDscan.Split.Quote.FramePointer.HomeStep
import SDscan.Split.Quote.FramePointer.LinkStep
import SDscan.Split.Quote.FramePointer.RegisterSteps

/-! [inferred] Close the actual source-prefix induction for private frame
pointers. Only accesses to public buffers remain as memory premises.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge indirect private-frame accesses without assuming generated tables.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem initial_context (run : Run 2) : Context run (sourceInitial run) := by
  refine ⟨initial_link_state run,?_,?_,initial_homes run⟩
  · intro i bound pc tag known
    have same : 0 = i := source_pc_injective _ 0 i (by decide) bound
      ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
    subst i
    rw [setup_initial] at known
    contradiction
  · intro i bound pc target known
    have same : 0 = i := source_pc_injective _ 0 i (by decide) bound
      ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
    subst i
    rw [frame16_initial] at known
    contradiction

theorem source_context (run : Run 2) (stores : PublicStoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state) : Context run state := by
  apply source_reachable_induction run (Context run) (initial_context run) ?_ state reached
  intro state i reached bound pc safe before
  exact ⟨links_step run stores state i reached bound pc safe before,
    setup_step run state i reached bound pc before,
    reg16_step run state i reached bound pc safe before,
    homes_step run stores state i reached bound pc before⟩

theorem source_quote_stores (run : Run 2) (stores : PublicStoreInvariant run) : QuoteStoreInvariant run := by
  intro state i reached bound pc notFrame address bytes stored
  have context := source_context run stores state reached
  have outside := nonframe_scope run stores state i reached bound pc context.reg16 notFrame address bytes stored
  exact scope_mono _ protectedSlots numericProtectedHomes _ _ outside
    (by intro offset member; exact List.mem_append_left _ member)

def PublicReadInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameRead (Dead.code i) = false → callback i = false →
  ∀ event ∈ Lower.accesses (Dead.code i) state.machine, event.load = true →
    ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte)

theorem source_indirect_reads (run : Run 2) (stores : PublicStoreInvariant run)
    (reads : PublicReadInvariant run) : IndirectReadInvariant run := by
  intro state i reached bound pc notFrame
  by_cases yes : callback i = true
  · exact callback_read_common run state i bound pc (source_context run stores state reached).reg16 yes
  · exact reads state i reached bound pc notFrame (Bool.eq_false_of_ne_true yes)

theorem quoteRow_of_public_invariants (reads : ∀ run : Run 2, PublicReadInvariant run)
    (stores : ∀ run : Run 2, PublicStoreInvariant run)
    (rootLimit : ∀ run : Run 2, RootLimitInvariant run) : QuoteRow := by
  exact quoteRow_of_root_invariants
    (fun run => source_indirect_reads run (stores run) (reads run))
    (fun run => source_quote_stores run (stores run)) rootLimit

#print axioms source_context
#print axioms quoteRow_of_public_invariants
end SDscan.Split.Quote.FramePointer
