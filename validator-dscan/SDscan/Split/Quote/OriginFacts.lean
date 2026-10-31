import SDscan.Split.Quote.OriginChecks

/-! [inferred] Dynamic return origins and indirect loads suffice for the
source flow/read invariants; direct cases have already been checked.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — separate source-only provenance from target transfer.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def ReturnOriginInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  Dead.code i = .branchReg 30 true →
  state.machine.x 30 = run.target.entry.machine.x 30 ∨
    ∃ next ∈ Dead.model.calls, state.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*next)

theorem source_flow_of_returns (run : Run 2) (returns : ReturnOriginInvariant run) : SourceFlowInvariant run := by
  intro state i reached bound pc
  by_cases ret : registerBranch (Dead.code i) = true
  · have actual := (origin_point i bound).2.2 ret
    rcases returns state i reached bound pc actual with host | ⟨next,member,atPC⟩
    · exact Or.inl (by change (Arm64.exec (Dead.code i) state.machine).pc = _; rw [actual]; exact host)
    · apply Or.inr
      refine ⟨next,?_,?_⟩
      · simpa only [Dead.next,actual] using member
      · change (Arm64.exec (Dead.code i) state.machine).pc = _
        rw [actual]
        exact atPC
  · exact Or.inr (direct_flow i state.machine run.a.imageBase pc (Bool.eq_false_of_ne_true ret) (origin_point i bound).1)

theorem source_reads_of_indirect (run : Run 2) (indirect : IndirectReadInvariant run) : SourceReadInvariant run := by
  intro state i reached bound pc
  by_cases direct : frameRead (Dead.code i) = true
  · exact frame_read_common run state (Dead.code i) (reached.frame run state) direct (origin_point i bound).2.1
  · exact indirect state i reached bound pc (Bool.eq_false_of_ne_true direct)

end SDscan.Split.Quote
