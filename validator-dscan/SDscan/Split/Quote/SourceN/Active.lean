import SDscan.Split.Quote.SourceN.Metadata

/-! [inferred] Prove the selected source control domain is closed from the
real entry; unreachable physical words cannot supply incoming numeric facts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge executable-domain membership on actual prefixes.
-/
namespace SDscan.Split.Quote.SourceN
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def Active (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → active i = true

theorem source_active (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : Active run state := by
  apply source_reachable_induction run (Active run) ?_ ?_ state reached
  · intro i bound pc
    have same : 0 = i := source_pc_injective _ 0 i (by decide) bound ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
    subst i
    exact initial_active
  · intro state i reached ib pc safe before j jb afterPC
    have edge := source_edge_of_flow run flow state i j reached ib jb pc afterPC
    exact (edge_checked i j ib (before i ib pc) edge).1

#print axioms source_active
end SDscan.Split.Quote.SourceN
