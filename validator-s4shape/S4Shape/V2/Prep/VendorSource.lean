import S4Shape.V2.Prep.VendorPrefix
import S4Shape.V2.Prep.AfterTarget
import S4Shape.V2.Prep.Activation

-- @ref LLP 0002.003#118-s4-the-route — identify the actual vendor identifier call with S3's bounded prepared-prefix checkpoint.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

def vendorIdentTarget : Stmt → Bool
  | .call _ "ident_end" _ _ => true
  | _ => false

def vendorAfterAllowed : Stmt → Bool
  | .call _ "ident_end" _ _ => false
  | .ret [.local "start@3890"] => false
  | _ => true

theorem vendor_tail_certificate : tasksTails vendorIdentTarget vendorAfterAllowed [.stmt LaserFragment.fn_949.body] = true := by decide +kernel

theorem ready_callers_exclude (ready : FrameReady fn c) : ∀ saved ∈ c.callers, saved.frame ≠ c.frame := by
  intro saved member same
  have rank := ready.2.2.2.2.2.2.2.2.2 saved member
  rw [same,ready.1] at rank
  omega

theorem vendor_source_discipline (pre : VendorPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo} c) :
    ScopeInvariant entry.frame entry.todo (TailTasks vendorIdentTarget vendorAfterAllowed) c := by
  obtain ⟨start,limit,entryReady,source,lower,upper,inputs⟩ := pre
  have initial : ScopeInvariant entry.frame entry.todo (TailTasks vendorIdentTarget vendorAfterAllowed)
      {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo} := by
    refine ⟨fun _ => ⟨[.stmt LaserFragment.fn_949.body],rfl,?_,vendor_tail_certificate⟩,?_⟩
    · exact ⟨by simpa only [List.any_cons,List.any_nil,Bool.or_false,prepTaskReturns] using vendor_returns_certificate,by decide +kernel⟩
    · intro saved member same
      exact False.elim (ready_callers_exclude entryReady.2 saved member same)
  exact tailSyntax_steps (c := {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo}) (vendor_oldActivation entryReady.2) (Nat.le_refl _) initial reached

/-- This is a bounded prefix of the existing S3 execution, not a new vendor contract. -/
theorem vendor_source_checkpoint (pre : VendorPre a entry) :
    ∃ count stop, Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo} stop ∧
      stop.frame = entry.frame ∧ stop.callers = entry.callers ∧
      ((∃ rest, stop.todo = .stmt (.ret [.local "start@3890"]) :: rest) ∨
       ∃ start limit rest, start ≤ limit ∧ limit ≤ a.n ∧
         stop.frame.read stop.state "$callArgument217" = .ok (u64 start) ∧
         stop.frame.read stop.state "$callArgument218" = .ok (u64 limit) ∧
         stop.todo = .stmt vendorIdentCallCode :: rest) := by
  obtain ⟨start,limit,entryReady,source,lower,upper,inputs⟩ := pre
  have ready := entryReady.2
  have rank : 1 < callRank entry.frame.function := by rw [ready.1]; decide
  have ranks : ∀ saved ∈ entry.callers, 1 < callRank saved.frame.function := by
    intro saved member
    exact Nat.lt_trans (by decide) (ready.2.2.2.2.2.2.2.2.2 saved member)
  have base : VendorBase a start limit entry :=
    ⟨source,ready.2.2.1,ready.2.2.2.1,
      ⟨(fun b hb => (ready.2.2.2.2.1 b hb).1),ready.2.2.2.2.2.2.2.2.1,
        Nat.lt_trans (by decide) rank,(fun saved member => Nat.lt_trans (by decide) (ranks saved member))⟩,
      rank,ranks,inputs⟩
  let afterCall := Stmt.seq vendorJInitCode (.seq vendorLoopCode vendorAfterCode)
  let suffix := Stmt.seq vendorCallCode afterCall
  let beforeBase := {entry with todo := .stmt suffix :: entry.todo}
  obtain ⟨env,flow,executed,choice⟩ := vendor_before a entry.state.mem start limit source.1.1.1 lower upper
  obtain ⟨middle,before,frame,effect,agrees,stack,returnHead⟩ := vendor_exec_return_sound beforeBase
    base.shape base.distinct base.source base.live (Simple.agrees_of_inputs base.inputs)
    (show returnsAllowed (fun es => es == [.local "start@3890"]) vendorBeforeCode = true from by decide +kernel) executed
  have path0 : Steps lexerS3 (1+before.count)
      {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo} middle := by
    rw [vendor_code]
    exact (Steps.single (step_seq lexerS3 entry vendorBeforeCode suffix)).trans before.segment.path
  have callers : middle.callers = entry.callers := checked_callers (c := beforeBase) before
  rcases choice with rfl | ⟨prefixLen,prefixBound,gap,letter,rfl,known⟩
  · obtain ⟨es,rest,pending,allowed⟩ := returnHead
    have same : es = [.local "start@3890"] := by simpa only [beq_iff_eq] using allowed
    subst es
    exact ⟨_,middle,path0,frame,callers,Or.inl ⟨rest,pending⟩⟩
  · have base0 : VendorBase a start limit middle := base.of_alloc frame callers effect
    let prepBase := {middle with todo := .stmt (.seq vendorIdentCallCode vendorCallAfterCode) :: .stmt afterCall :: entry.todo}
    have prepInputs : Inputs middle (vendorReadyEnv start limit prefixLen) := fun pair member => agrees _ _ (known pair member)
    obtain ⟨prepared,prep,frame1,effect1,agree1,stack1⟩ := vendor_exec_sound prepBase base0.shape base0.distinct
      base0.source base0.live (Simple.agrees_of_inputs prepInputs) (vendor_call_prep a middle.state.mem start limit prefixLen)
    have middleTodo : middle.todo = .stmt suffix :: entry.todo := by cases before.segment; assumption
    have prefixPath : Steps lexerS3 2 middle {prepBase with todo := .stmt vendorCallPrepCode :: prepBase.todo} := by
      have first := step_seq lexerS3 {middle with todo := entry.todo} vendorCallCode afterCall
      have eta : {middle with todo := .stmt suffix :: entry.todo} = middle := by cases middle; simp_all
      change step lexerS3 {middle with todo := .stmt suffix :: entry.todo} = _ at first
      rw [eta] at first
      exact (Steps.single first).trans (Steps.single (step_seq lexerS3 {middle with todo := .stmt afterCall :: entry.todo}
        vendorCallPrepCode (.seq vendorIdentCallCode vendorCallAfterCode)))
    have prepTodo : prepared.todo = .stmt (.seq vendorIdentCallCode vendorCallAfterCode) :: .stmt afterCall :: entry.todo := by
      cases prep.segment; assumption
    let checkpoint := {prepared with todo := .stmt vendorIdentCallCode :: .stmt vendorCallAfterCode :: .stmt afterCall :: entry.todo}
    have last : step lexerS3 prepared = .next checkpoint := by
      have next := step_seq lexerS3 {prepared with todo := .stmt afterCall :: entry.todo} vendorIdentCallCode vendorCallAfterCode
      have eta : {prepared with todo := .stmt (.seq vendorIdentCallCode vendorCallAfterCode) :: .stmt afterCall :: entry.todo} = prepared := by
        cases prepared; simp_all
      change step lexerS3 {prepared with todo := .stmt (.seq vendorIdentCallCode vendorCallAfterCode) :: .stmt afterCall :: entry.todo} = _ at next
      rw [eta] at next
      exact next
    refine ⟨_,checkpoint,path0.trans (prefixPath.trans (prep.segment.path.trans (Steps.single last))),frame1.trans frame,
      (checked_callers (c := prepBase) prep).trans callers,Or.inr ⟨start+prefixLen,limit,_,Nat.le_of_lt gap,upper,?_,?_,rfl⟩⟩
    · exact agree1 _ _ rfl
    · exact agree1 _ _ rfl

theorem vendor_ident_source : VendorIdentSource := by
  intro a entry c count pre reached same site rest pending
  obtain ⟨start0,limit0,entryReady,source0,lower0,upper0,inputs0⟩ := pre
  have pre : VendorPre a entry := ⟨start0,limit0,entryReady,source0,lower0,upper0,inputs0⟩
  have old := vendor_oldActivation entryReady.2
  have initialExclude := ready_callers_exclude entryReady.2
  have exclude := current_callers_exclude old initialExclude reached same
  have bound : entry.state.nextCell ≤ c.state.nextCell := steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo}) reached
  have discipline := vendor_source_discipline pre reached
  obtain ⟨checkpointCount,checkpoint,path,checkpointFrame,checkpointCallers,choice⟩ := vendor_source_checkpoint pre
  have checkpointBound : entry.state.nextCell ≤ checkpoint.state.nextCell := steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_949.body :: entry.todo}) path
  have checkpointExclude : ∀ saved ∈ checkpoint.callers, saved.frame ≠ entry.frame := by
    rw [checkpointCallers]
    exact initialExclude
  by_cases earlier : count < checkpointCount
  · have suffix := cancel_prefix reached path (Nat.le_of_lt earlier)
    rcases choice with ⟨tail,returned⟩ | ⟨start,limit,tail,lower,upper,read0,read1,call⟩
    · have heads := afterTarget_heads old bound discipline same exclude pending (by rfl) (by omega) suffix checkpointFrame returned
      cases heads
    · have heads := afterTarget_heads old bound discipline same exclude pending (by rfl) (by omega) suffix checkpointFrame call
      cases heads
  · have suffix := cancel_prefix path reached (by omega)
    rcases choice with ⟨tail,returned⟩ | ⟨start,limit,tail,lower,upper,read0,read1,call⟩
    · generalize countEq : count-checkpointCount = remaining at suffix
      cases suffix with
      | refl => cases (List.cons.inj (pending.symm.trans returned)).1
      | cons first later =>
        have absent := frameAbsent_steps old (Nat.le_trans checkpointBound (step_nextCell_mono first))
          (return_next_frameAbsent returned checkpointFrame checkpointExclude first) later
        exact False.elim (absent.1 same)
    · by_cases later : checkpointCount < count
      · have checkpointDiscipline := vendor_source_discipline pre path
        have heads := afterTarget_heads old checkpointBound checkpointDiscipline checkpointFrame checkpointExclude call (by rfl)
          (by omega) suffix same pending
        cases heads
      · have equal : count = checkpointCount := by omega
        subst count
        have zero : Steps lexerS3 0 checkpoint c := by simpa only [Nat.sub_self] using suffix
        cases zero
        exact ⟨start,limit,lower,upper,read0,read1⟩

theorem vendor_prepared_rows
    (interface : SameInterface q) (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (identLookup : q.function "ident_end" = .ok V2.shapeIdent) :
    PreparedSiteRows q LaserFragment.fn_949 VendorPre (fun _ _ _ => False) []
      Bool (vendorCallees V2.shapeIdent) (fun _ => True) :=
  vendor_prepared_rows_of_ident_source interface atLookup identLookup vendor_ident_source

theorem vendor_call_sites
    (interface : SameInterface q) (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (identLookup : q.function "ident_end" = .ok V2.shapeIdent) :
    CallSites q vendorRow (Sync (fun _ _ _ => False) []) Bool (vendorCallees V2.shapeIdent) (fun _ => True) :=
  vendor_call_sites_of_prep_rows (vendor_prepared_rows interface atLookup identLookup)

#print axioms vendor_ident_source
#print axioms vendor_prepared_rows
#print axioms vendor_call_sites

end S4Shape.Callee
