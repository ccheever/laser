import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.RootFrozen

-- @ref LLP 0002.003#118-s4-the-route — all actual frozen root/scan/vendor call preparations succeed from their original caller contracts and prefixes alone.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

 theorem call_prepared_of_source
    (ready : FrameReady fn entry) (old : OldActivation lexerS3 entry.frame entry.state.nextCell)
    (run : FrozenRun fn a entry footprint mutable)
    (reached : Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    ∃ entered, prepareCall lexerS3 {c with todo := rest} dst name args = .ok entered := by
  have inside : count < run.count := by
    apply Nat.lt_of_not_ge
    intro bound
    have suffix := cancel_prefix run.segment.path reached bound
    have exclude : ∀ saved ∈ run.exit.callers, saved.frame ≠ entry.frame := by
      rw [run.effect.2.1]
      exact ready_callers_exclude ready
    obtain ⟨es,tail,returned⟩ : ∃ es tail, run.exit.todo = .stmt (.ret es) :: tail := by
      cases run.segment with
      | returned path pending scope evaluated => exact ⟨_,_,pending⟩
    generalize remainingEq : count-run.count = remaining at suffix
    cases suffix with
    | refl => cases (List.cons.inj (pending.symm.trans returned)).1
    | cons first later =>
      have absent := frameAbsent_steps old (Nat.le_trans run.effect.2.2.1 (step_nextCell_mono first))
        (return_next_frameAbsent returned run.effect.1 exclude first) later
      exact absent.1 same
  have suffix := cancel_prefix reached run.segment.path (Nat.le_of_lt inside)
  obtain ⟨after_,first⟩ := next_of_steps_positive (by omega) suffix
  have transfer : FrameTransfer c := by simp only [FrameTransfer,pending]
  cases Frames.sourceTransfer lexerS3 c after_ transfer first with
  | call dst' name' args' site' rest' todo prepared =>
    have heads := List.cons.inj (pending.symm.trans todo)
    cases heads.1
    cases heads.2
    exact ⟨after_,prepared⟩
  | returned es values tail todo evaluated returned => cases (List.cons.inj (pending.symm.trans todo)).1
  | implicit todo void returned => simp only [pending,List.cons_ne_nil] at todo

 theorem root_call_prepared_of_source (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    ∃ entered, prepareCall lexerS3 {c with todo := rest} dst name args = .ok entered := by
  obtain ⟨run⟩ := prep_root_frozen a entry pre
  have ready := root_pre_ready pre
  exact call_prepared_of_source ready (root_oldActivation ready) run reached same pending

 theorem scan_call_prepared_of_source (pre : ScanPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    ∃ entered, prepareCall lexerS3 {c with todo := rest} dst name args = .ok entered := by
  obtain ⟨run⟩ := scan_frozen a entry pre
  obtain ⟨s,start,finish,available,entryReady,ready,inputs⟩ := pre
  exact call_prepared_of_source entryReady.2 (scan_oldActivation entryReady.2) run reached same pending

#print axioms root_call_prepared_of_source
#print axioms scan_call_prepared_of_source
end S4Shape.Callee
