import SDscan.Split.HelperIdent.CleanupScope
import SDscan.Split.HelperIdent.TuneFrameChecks
import SShape.Split.Safety.Source

/-! [inferred] Preserve the stronger frame monitor through the already
checked actual tuning cursor, using equality of actual access addresses.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — infer descriptor provenance from executed prefixes.
-/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open SShape.Split.Values SShape.Split.Values.Monitor
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
attribute [local irreducible] STune.Certificate.proposal STune.Certificate.source STune.Certificate.selected STune.Certificate.point

theorem tune_candidate (run : STune.Run) (source target : FragmentV1Machine.State)
    (cursor : STune.Split.Values.Cursor run source target)
    (primitive : Primitive run.a.frames cursor.instruction source)
    (candidate : Instr) (chosen : cursor.next = some candidate) : Primitive run.a.frames candidate target := by
  obtain ⟨after,step,_ran⟩ := cursor.certificate.next_prefix cursor.offset cursor.bound cursor.values cursor.ran
  have obligations := STune.Split.Values.checked_one cursor.block cursor.values after cursor.offset step
  have semantics := STune.Split.Values.checked_semantics cursor.block cursor.values after cursor.offset step
  have forms := STune.Split.Values.extra_forms cursor.index cursor.instruction cursor.next rfl rfl obligations.2.2.1
  have shape : candidateShape cursor.instruction candidate = true := by
    have checked := (Bool.and_eq_true_iff.mp (old_checked cursor.index cursor.indexBound)).1
    exact List.all_eq_true.mp checked candidate (by change _ ∈ cursor.next.toList; rw [chosen]; simp)
  cases candidate with
  | memory load size dst base addr =>
    by_cases targetBase : base = 6
    · subst base
      trivial
    · cases actual : cursor.instruction <;> simp only [candidateShape,actual] at shape <;> try contradiction
      case memory other width rt rn mode =>
        obtain ⟨rfl,rfl⟩ := of_decide_eq_true shape
        have checked := obligations.2.2.2
        change STune.Symbolic.step cursor.index cursor.values = some after at checked
        rw [STune.Split.Values.Replay.bridge] at checked
        change STune.Split.Values.Replay.step cursor.index cursor.instruction cursor.next cursor.values = some after at checked
        rw [actual,chosen,STune.Split.Values.Replay.memory_eq] at checked
        obtain ⟨_load,_width,term,leftAddress,rightAddress,_payload,_result⟩ :=
          STune.Split.Values.memory_checked cursor.index load size rt rn mode load size dst base addr cursor.values after checked
        obtain ⟨environment,_based,_adrs,left,right⟩ := cursor.meaning
        have sourceForm := forms.1
        rw [actual] at sourceForm
        have address := STune.Split.Values.memory_address cursor.values environment source.machine target.machine left right
          load size rt rn dst base mode addr term sourceForm (forms.2.1 _ (by rw [chosen]; simp)) leftAddress rightAddress
        have sourceBase : rn ≠ 6 := by
          intro equal
          have frame := tune_frame cursor.index cursor.indexBound
          change tuneFrame cursor.index = true at frame
          unfold tuneFrame at frame
          change STune.Certificate.source cursor.index = _ at actual
          rw [actual,equal] at frame
          change (STune.Certificate.selected cursor.index).toList.all (fun i => match i with
            | .memory _ _ _ rn _ => rn == 6
            | _ => false) = true at frame
          have targetFrame := List.all_eq_true.mp frame (.memory load size dst base addr) (by change _ ∈ cursor.next.toList; rw [chosen]; simp)
          simp only [beq_iff_eq] at targetFrame
          exact targetBase targetFrame
        rw [actual] at primitive
        have sourceEvents : ∀ event ∈ Lower.accesses (.memory load size rt rn mode) source.machine, Classified run.a.frames event := by
          unfold Primitive at primitive
          split at primitive
          · rename_i equal
            exact False.elim (sourceBase (Instr.memory.inj equal).2.2.2.1)
          · exact primitive
        apply primitive_of_events
        intro event member
        simp only [Lower.accesses,List.mem_singleton] at member
        subst event
        rw [←address]
        exact sourceEvents _ (List.mem_singleton_self _)
  | pair load size rt rt2 rn mode =>
    have form : STune.Split.Values.instructionForm (.pair load size rt rt2 rn mode) = true :=
      forms.2.1 _ (by rw [chosen]; simp)
    simp [STune.Split.Values.instructionForm,STune.Split.Values.scalarForm,SPromote.Static.effects] at form
  | literal size rt off =>
    have form : STune.Split.Values.instructionForm (.literal size rt off) = true :=
      forms.2.1 _ (by rw [chosen]; simp)
    simp [STune.Split.Values.instructionForm,STune.Split.Values.scalarForm,SPromote.Static.effects] at form
  | _ =>
    apply no_events
    rfl

theorem tune_projected (run : STune.Run) (instructions : List Instr) (source target : FragmentV1Machine.State)
    (cursor : STune.Split.Values.Cursor run source target)
    (located : Word.Located SClean.cleanImage instructions source)
    (safe : Word.Safe instructions source)
    (reads : STune.Split.Values.SourceReads.Path run.a instructions source)
    (returns : STune.Split.Values.SourceReads.ReturnsPath run.a (run.target.machine.x 30) instructions source)
    (scope : Path run.a.frames instructions source) :
    Path run.a.frames (STune.project instructions source) target := by
  induction instructions generalizing source target with
  | nil => trivial
  | cons instruction rest ih =>
    have actual := cursor.source_instruction instruction located.1
    subst instruction
    obtain ⟨done⟩ := STune.Split.Values.actual_row run source target cursor safe.1 reads.1 returns.1
    rw [cursor.project_cons rest,append]
    refine ⟨?_,?_⟩
    · cases chosen : cursor.next with
      | none => trivial
      | some candidate => exact ⟨tune_candidate run source target cursor scope.1 candidate chosen,trivial⟩
    · have execute : Word.execute cursor.next.toList target = cursor.targetAfter := by
        change Word.execute cursor.next.toList target = STune.Split.Values.optional cursor.next target
        cases cursor.next <;> rfl
      rw [execute]
      by_cases empty : rest = []
      · subst rest
        trivial
      · rcases done.control with graph | root
        · obtain ⟨nextCursor⟩ := STune.Split.Values.row_next run source target cursor done graph
          exact ih cursor.sourceAfter cursor.targetAfter nextCursor located.2 safe.2 reads.2 returns.2 scope.2
        · cases rest with
          | nil => contradiction
          | cons instruction tail =>
            obtain ⟨index,bound,_lookup,pc⟩ := located.2.1
            have within : index < 6027 := by rw [←SClean.DecodeFacts.instruction_count]; exact bound
            have base : cursor.sourceAfter.entry.input.imageBase = run.a.imageBase := by
              change source.entry.input.imageBase = _
              rw [cursor.machine.sourceEntry]
              rfl
            rw [base] at pc
            exact False.elim (STune.Split.Values.host_outside run index (Nat.le_of_lt within)
              (pc.symm.trans root.sourceReturn))

theorem tuned (run : STune.Run) : Path run.a.frames run.tuned run.target := by
  obtain ⟨cursor⟩ := STune.Split.Values.initial_cursor run
  exact tune_projected run run.instructions (STune.Reference.state run.a run.target) run.target cursor
    run.located run.safe (STune.Split.Values.SourceReads.source_reads run)
    (STune.Split.Values.SourceReads.source_returns run)
    (STune.Split.Values.SourceReads.transfer (fun a code state => Path a.frames code state) cleaned run)

theorem shape_source (run : SShape.Run) :
    Path run.a.frames run.instructions (SShape.Reference.state run.a run.target) := by
  obtain ⟨old,input,state,instructions⟩ := SShape.Split.Safety.source_antecedent run
  have result := tuned old
  rw [input,state,instructions] at result
  exact result

#print axioms tuned
#print axioms shape_source
end SDscan.Split.HelperIdent.FrameScope
