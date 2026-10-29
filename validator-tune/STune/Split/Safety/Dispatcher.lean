import STune.Split.Safety.DispatchFacts
import STune.Split.Safety.Trace

/-! [inferred] Every reached successful replay row is one of the independently
proved machine cases below. No other tuned row or target correctness premise
is imported into this dispatcher.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the local semantics callback used by the safety trace induction.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.point SClean.Position.source SClean.Position.target SClean.Position.kept
  Certificate.point Certificate.kept Certificate.source Certificate.target

theorem row_sound (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a) : RowSound run old := by
  intro cursor sources source target before result oldValues invariant active sourceSafe prior checked oldChecked
  have sourcePC := invariant.pcs.2
  rw [sameInput] at sourcePC
  obtain ⟨environment,left,right,bases⟩ := active.values
  generalize actual : Local.sourceOption cursor.index = proposed at checked
  cases proposed with
  | none =>
    have targetNone := source_none_target cursor.index actual
    have same : result = Replay.interpret before := by
      unfold Replay.step at checked
      rw [actual,targetNone] at checked
      exact (Option.some.inj checked).symm
    rw [same]
    exact row_none run cursor (Replay.interpret before) environment source target actual left right bases active.heap active.origins sourcePC active.pc
  | some instruction =>
    have ordinary : scalarPair instruction (Local.targetOption cursor.index) (Replay.interpret before) = some result →
        RawResult run cursor result source target := by
      intro accepted
      exact scalar_dispatch run cursor before source target active instruction result actual accepted sourcePC
    have conditional : ∀ off, ControlFacts.offset instruction = some off → RawResult run cursor result source target := by
      intro off offset
      obtain ⟨other,guard,selected,first,second,same⟩ := conditional_checked cursor instruction off (Replay.interpret before) result actual offset checked
      rw [same]
      exact row_conditional run cursor before source target active instruction other guard actual selected first second sourcePC
    cases instruction with
    | memory load size rt rn mode =>
      obtain ⟨off,rfl⟩ := source_memory_offset cursor load size rt rn mode actual
      rcases memory_target cursor (Replay.interpret before) result load size rt rn off actual checked with deleted | retained
      · obtain ⟨rfl,targetNone⟩ := deleted
        have same : result = ⟨Replay.update (Replay.interpret before).source rt.toNat (Replay.atom 2 cursor.index 0),(Replay.interpret before).target⟩ := by
          unfold Replay.step at checked
          rw [actual,targetNone] at checked
          exact (Option.some.inj checked).symm
        rw [same]
        exact deleted_load run cursor before source target active size rt rn off actual targetNone prior sourcePC
      · obtain ⟨otherLoad,otherSize,otherRt,otherRn,otherMode,selected⟩ := retained
        have accepted := memory_checked cursor (Replay.interpret before) result load size rt rn (.offset off)
          otherLoad otherSize otherRt otherRn otherMode actual selected checked
        cases accepted.loadEqual
        cases accepted.sizeEqual
        cases load with
        | true =>
          rw [accepted.loaded rfl]
          exact retained_load run old sameInput cursor sources source target before invariant active size rt rn off otherRt otherRn otherMode
            actual selected prior accepted.address sourceSafe oldValues oldChecked
        | false =>
          obtain ⟨same,payload⟩ := accepted.stored rfl
          rw [same]
          exact retained_store run old sameInput cursor sources source target before invariant active size rt rn off otherRt otherRn otherMode
            actual selected sourceSafe accepted.address payload oldValues oldChecked
    | branch link off =>
      obtain ⟨newOff,selected,_relocation⟩ := ControlFacts.branch_target cursor link off actual
      cases link with
      | false =>
        have same : result = Replay.interpret before := by
          unfold Replay.step at checked
          rw [actual,selected] at checked
          exact (Option.some.inj checked).symm
        rw [same]
        exact row_jump run cursor before source target active off actual sourcePC
      | true =>
        have same : result = ⟨Replay.update (Replay.interpret before).source 30 zero,Replay.update (Replay.interpret before).target 30 zero⟩ := by
          unfold Replay.step at checked
          rw [actual,selected] at checked
          exact (Option.some.inj checked).symm
        rw [same]
        exact row_call run cursor before source target active off actual sourcePC
    | branchCond condition off => exact conditional off rfl
    | compareBranch width nonzero register off => exact conditional off rfl
    | testBranch nonzero register bit off => exact conditional off rfl
    | branchReg register returned =>
      have form := cursor.source_form _ actual
      have shape : register = 30 ∧ returned = true := of_decide_eq_true form
      obtain ⟨rfl,rfl⟩ := shape
      have selected := ControlFacts.return_target cursor actual
      have same : result = Replay.interpret before := by
        unfold Replay.step at checked
        rw [actual,selected] at checked
        exact (Option.some.inj checked).symm
      rw [same]
      exact row_return run old cursor sources source target before invariant active actual
    | adr page destination off =>
      cases page with
      | true =>
        apply ordinary
        unfold Replay.step at checked
        rw [actual] at checked
        exact checked
      | false =>
        cases selected : Local.targetOption cursor.index with
        | none =>
          have same : result = ⟨Replay.update (Replay.interpret before).source destination.toNat (Replay.atom 4 (SClean.Position.point cursor.index) 0),
            (Replay.interpret before).target⟩ := by
            unfold Replay.step at checked
            rw [actual,selected] at checked
            exact (Option.some.inj checked).symm
          rw [same]
          exact row_adr_deleted run cursor (Replay.interpret before) environment source target destination off actual selected
            left right bases active.heap active.origins sourcePC active.pc
        | some other =>
          cases other with
          | adr otherPage otherDestination otherOff =>
            cases otherPage with
            | true =>
              apply ordinary
              unfold Replay.step at checked
              rw [actual,selected] at checked
              exact checked
            | false =>
              have accepted : (if (BitVec.ofNat 64 (4*SClean.Position.point cursor.index)+off).toNat < 24108 then none else
                some ⟨Replay.update (Replay.interpret before).source destination.toNat (poolTerm (SClean.Position.point cursor.index) off),
                  Replay.update (Replay.interpret before).target otherDestination.toNat (poolTerm (SClean.Position.point cursor.index) off)⟩) = some result := by
                unfold Replay.step at checked
                rw [actual,selected] at checked
                simpa only [poolTerm] using checked
              split at accepted
              · contradiction
              · rename_i outside
                rw [(Option.some.inj accepted).symm]
                exact row_adr_retained run cursor (Replay.interpret before) environment source target destination otherDestination off otherOff actual selected
                  (by omega) left right bases active.heap active.origins sourcePC active.pc
          | _ =>
            apply ordinary
            unfold Replay.step at checked
            rw [actual,selected] at checked
            exact checked
    | _ =>
      apply ordinary
      unfold Replay.step at checked
      rw [actual] at checked
      exact checked

end STune.Split.Safety
