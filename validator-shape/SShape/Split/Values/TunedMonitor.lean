import SShape.Split.Values.Checks
import STune.SourceWitness
import STune.Split.Control.Proof
import SClean.Split.Values.PathUnique

/-!
[inferred] Transfer the preceding pass's actual read and return monitor to
this pass's arbitrary located returning source trace. No shaped-row theorem
is used to justify these source facts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive reached source facts by deterministic execution.
-/
namespace SShape.Split.Values.Monitor
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.proposal Certificate.source Certificate.point demands
attribute [local irreducible] STune.Certificate.proposal STune.Certificate.source STune.Certificate.selected STune.Certificate.point

abbrev Footprint := STune.Split.Values.SourceReads.Primitive
abbrev Domain := STune.Split.Values.SourceReads.Domain

def Return (a : EntryInput) (host : Addr) (instruction : Instr) (state : FragmentV1Machine.State) : Prop :=
  if instruction = .branchReg 30 true then
    (state.machine.x 30 = host ∧ (demand (sourceIndex state)).next = []) ∨
      ∃ next ∈ (demand (sourceIndex state)).next, state.machine.x 30 = a.imageBase+BitVec.ofNat 64 (4*next)
  else True

def Path (a : EntryInput) (host : Addr) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => Footprint a instruction state ∧ Return a host instruction state ∧ Path a host rest (Word.exec instruction state)

theorem append (a : EntryInput) (host : Addr) (left right : List Instr) (state : FragmentV1Machine.State) :
    Path a host (left++right) state ↔ Path a host left state ∧ Path a host right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [Path,Word.execute]
  | cons instruction rest ih => simp [Path,Word.execute,ih,and_assoc]

theorem candidate_footprint (run : STune.Run) (source target : FragmentV1Machine.State)
    (cursor : STune.Split.Values.Cursor run source target)
    (primitive : Footprint run.a cursor.instruction source)
    (candidate : Instr) (chosen : cursor.next = some candidate) : Footprint run.a candidate target := by
  obtain ⟨after,step,_ran⟩ := cursor.certificate.next_prefix cursor.offset cursor.bound cursor.values cursor.ran
  have obligations := STune.Split.Values.checked_one cursor.block cursor.values after cursor.offset step
  have semantics := STune.Split.Values.checked_semantics cursor.block cursor.values after cursor.offset step
  have forms := STune.Split.Values.extra_forms cursor.index cursor.instruction cursor.next rfl rfl obligations.2.2.1
  have shape : candidateShape cursor.instruction candidate = true := by
    have checked := (Bool.and_eq_true_iff.mp (old_checked cursor.index cursor.indexBound)).1
    exact List.all_eq_true.mp checked candidate (by change _ ∈ cursor.next.toList; rw [chosen]; simp)
  cases candidate with
  | memory load size dst base addr =>
    by_cases targetLink : dst = 30
    · simp [Footprint,STune.Split.Values.SourceReads.Primitive,targetLink]
    · cases actual : cursor.instruction <;> simp only [candidateShape,actual] at shape <;> try contradiction
      case memory other width rt rn mode =>
        obtain ⟨rfl,rfl⟩ := of_decide_eq_true shape
        have parity := semantics.2.2
        change STune.Split.Values.linkParity cursor.instruction cursor.next = true at parity
        rw [actual,chosen] at parity
        have ordinary : rt ≠ 30 := by
          intro equal
          subst rt
          simp only [STune.Split.Values.linkParity,decide_eq_true_eq] at parity
          exact targetLink (Eq.mp parity trivial)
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
        rw [actual] at primitive
        simp only [Footprint,STune.Split.Values.SourceReads.Primitive,ordinary,targetLink,↓reduceIte] at primitive ⊢
        rw [←address]
        exact primitive
  | _ => trivial

theorem candidate_return (run : STune.Run) (source target : FragmentV1Machine.State)
    (cursor : STune.Split.Values.Cursor run source target)
    (done : STune.Split.Values.RowDone run source target cursor)
    (candidate : Instr) (chosen : cursor.next = some candidate) : Return run.a (run.target.machine.x 30) candidate target := by
  unfold Return
  by_cases returned : candidate = .branchReg 30 true
  · rw [if_pos returned]
    subst candidate
    have shape : cursor.instruction = .branchReg 30 true := by
      have checked := (Bool.and_eq_true_iff.mp (old_checked cursor.index cursor.indexBound)).1
      have found := List.all_eq_true.mp checked (.branchReg 30 true) (by change _ ∈ cursor.next.toList; rw [chosen]; simp)
      exact of_decide_eq_true found
    have kept := STune.Split.Values.selected_some cursor.index _ chosen.symm
    have targetBound : STune.Certificate.point cursor.index < 4419 := STune.Sound.target_bound cursor.index cursor.indexBound kept
    have targetIndex : sourceIndex target = STune.Certificate.point cursor.index := by
      have base : target.entry.input.imageBase = run.a.imageBase := by rw [cursor.machine.targetEntry,run.entry.canonical]; rfl
      exact sourceIndex_of_pc target _ targetBound (by rw [base]; exact cursor.machine.targetPC)
    rw [targetIndex]
    have checked := (Bool.and_eq_true_iff.mp (old_checked cursor.index cursor.indexBound)).2
    rw [show STune.Certificate.source cursor.index = .branchReg 30 true from shape,kept] at checked
    simp only [decide_true,Bool.true_and,↓reduceIte,Bool.and_eq_true] at checked
    rcases done.control with graph | root
    · obtain ⟨next,member,_sourcePC,targetPC⟩ := graph
      refine Or.inr ⟨STune.Certificate.point next,of_decide_eq_true (List.all_eq_true.mp checked.1 next member),?_⟩
      have pc : cursor.targetAfter.machine.pc = target.machine.x 30 := by rw [STune.Split.Values.Cursor.targetAfter,chosen]; rfl
      exact pc.symm.trans targetPC
    · refine Or.inl ⟨?_,?_⟩
      · have pc : cursor.targetAfter.machine.pc = target.machine.x 30 := by rw [STune.Split.Values.Cursor.targetAfter,chosen]; rfl
        exact pc.symm.trans root.targetReturn
      · rw [if_pos root.bound] at checked
        exact of_decide_eq_true checked.2
  · rw [if_neg returned]
    trivial

theorem projected (run : STune.Run) (instructions : List Instr) (source target : FragmentV1Machine.State)
    (cursor : STune.Split.Values.Cursor run source target)
    (located : Word.Located SClean.cleanImage instructions source)
    (safe : Word.Safe instructions source)
    (reads : STune.Split.Values.SourceReads.Path run.a instructions source)
    (returns : STune.Split.Values.SourceReads.ReturnsPath run.a (run.target.machine.x 30) instructions source) :
    Path run.a (run.target.machine.x 30) (STune.project instructions source) target := by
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
      | some candidate => exact ⟨candidate_footprint run source target cursor reads.1 candidate chosen,
          candidate_return run source target cursor done candidate chosen,trivial⟩
    · have execute : Word.execute cursor.next.toList target = cursor.targetAfter := by
        change Word.execute cursor.next.toList target = STune.Split.Values.optional cursor.next target
        cases cursor.next <;> rfl
      rw [execute]
      by_cases empty : rest = []
      · subst rest
        trivial
      · rcases done.control with graph | root
        · obtain ⟨nextCursor⟩ := STune.Split.Values.row_next run source target cursor done graph
          exact ih cursor.sourceAfter cursor.targetAfter nextCursor located.2 safe.2 reads.2 returns.2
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

theorem canonical (run : STune.Run) : Path run.a (run.target.machine.x 30) run.tuned run.target := by
  obtain ⟨cursor⟩ := STune.Split.Values.initial_cursor run
  exact projected run run.instructions (STune.Reference.state run.a run.target) run.target cursor
    run.located run.safe (STune.Split.Values.SourceReads.source_reads run)
    (STune.Split.Values.SourceReads.source_returns run)

theorem source_path (run : SShape.Run) :
    Path run.a (run.target.machine.x 30) run.instructions (Reference.state run.a run.target) := by
  let source := Reference.state run.a run.target
  have entry := Reference.artifact run.a run.target run.entry
  have contract := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine run.a run.memory run.target run.machine
  obtain ⟨old,argument,_memory,target,_ir⟩ := STune.SourceWitness.paired run.a source.machine.mem source contract machine entry
  have control := STune.Split.Control.proof old
  have monitor := canonical old
  rw [argument,target] at monitor
  rw [target] at control
  have small : 4*STune.tunedImage.intentions.length < 2^64 := by
    rw [STune.DecodeFacts.instruction_count]
    decide
  have outside : ∀ index, index < STune.tunedImage.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ source.entry.machine.x 30 := by
    intro index bound equal
    have code := Word.codePC_index lexerS3 STune.tunedImage run.a STune.tuned_placement entry.aligned
      (by rw [←entry.extent]; exact entry.noWrap) index bound
    have hostOutside := entry.returnOutside
    change ¬ InsideImage STune.tunedImage.words run.a.imageBase (source.machine.x 30) at hostOutside
    change run.a.imageBase+BitVec.ofNat 64 (4*index) = source.machine.x 30 at equal
    rw [equal] at code
    exact hostOutside code.2.1
  have returned : (Word.execute old.tuned source).machine.pc = source.entry.machine.x 30 := by
    simpa only [STune.Run.targetFinal,target] using control.2
  have same := SClean.Split.Values.returning_paths_unique STune.tunedImage (source.entry.machine.x 30)
    run.instructions old.tuned source small outside run.located control.1 run.returned returned
  rw [same]
  exact monitor

#print axioms source_path

end SShape.Split.Values.Monitor
