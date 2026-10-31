import SDscan.Split.Quote.ReachableInduction

/-! [inferred] Recover a static successor from an actual indexed source step.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — use real safe source prefixes for numeric invariants.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false

theorem source_edge_of_flow (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (i j : Nat) (reached : SourceReachable run state) (ib : i < 4359) (jb : j < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i))
    (afterPC : (Word.exec (Dead.code i) state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j)) : j ∈ Dead.next i := by
  rcases flow state i reached ib pc with host | ⟨next,edge,nextPC⟩
  · have outside := source_point_outside run state (reached.entry run state) j (by simpa [sourceImage] using jb)
    have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
    rw [input] at outside
    exact False.elim (outside (afterPC.symm.trans host))
  · have checked := dead_point_checked i ib
    simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    have nextBound := (of_decide_eq_true (List.all_eq_true.mp checked.2 next edge)).1
    have same : next = j := source_pc_injective _ next j nextBound jb (nextPC.symm.trans afterPC)
    exact same ▸ edge

end SDscan.Split.Quote
