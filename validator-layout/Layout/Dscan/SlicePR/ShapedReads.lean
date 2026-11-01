import Layout.Dscan.SlicePR.NewlineKept

/-! [inferred] Strengthen the shape byte monitor with fixed-region provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — only the threshold opcode may read the pool.
-/
namespace Layout.Dscan.SlicePR.ShapedReads
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line SDscan.Split.Line.Baseline SShape.Split.Memory
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def Path (a : EntryInput) := SDscan.Split.Bridge.PolicyPath (ReadGuard a)

theorem path_append (a : EntryInput) (left right : List Instr) (s : FragmentV1Machine.State) :
    Path a (left++right) s ↔ Path a left s ∧ Path a right (Word.execute left s) :=
  SDscan.Split.Bridge.policyPath_append _ _ _ _

theorem pure_path (a : EntryInput) (code : List Instr) (s : FragmentV1Machine.State)
    (checked : code.all SPromote.PureSound.supported = true) : Path a code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    refine ⟨?_,ih _ parts.2⟩
    intro size rt rn mode actual
    subst i
    simp [SPromote.PureSound.supported] at parts

theorem ordinary_domain (run : SShape.Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (target : FragmentV1Machine.State) (pair : Machine run i (Trace.stateAt run head) target) :
    ReadGuard run.a (SShape.Checker.relocated i) target := by
  intro size rt rn mode actual ordinary byte small
  have domain := Baseline.ordinary_domain run head word tail split i bound outside normal target pair
    true size rt rn mode actual ordinary byte small
  refine ⟨domain,?_⟩
  by_cases pool : target.machine.pc = run.a.imageBase+9352
  · exact Or.inl pool
  · apply Or.inr
    have shape := Baseline.relocated_memory i true size rt rn mode actual
    have old := (Trace.instruction run head word tail split i bound pair.sourcePC).trans shape
    obtain ⟨front⟩ := source_front run head word tail split
    have fixed := ScalarFixed.shaped_source_fixed run head word front true size rt rn mode old ordinary
      (Or.inr (by
        intro same
        have equal : i = ScalarFixed.tunedPool := SDscan.Split.Line.index_unique run.a.imageBase i ScalarFixed.tunedPool
          (by omega) (by have := ScalarFixed.pool_points.1; omega) (pair.sourcePC.symm.trans same)
        have targetPC := pair.targetPC
        rw [equal,ScalarFixed.pool_points.2] at targetPC
        exact pool targetPC)) byte small
    have address := (memory_address i bound outside normal _ target.machine pair.shared
      true size rt rn mode shape ordinary).1
    rw [address] at fixed
    exact fixed

structure ScopedSegment (run : SShape.Run) (head remaining : List Instr) (target : FragmentV1Machine.State) where
  segment : SShape.Split.Memory.Segment run head remaining target
  domain : Path run.a segment.emitted target
  stores : Stores run.a segment.emitted target

theorem segment_domain (run : SShape.Run) (head remaining : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (special : Demand.special i = true)
    (pair : Machine run i (Trace.stateAt run head) target) : Nonempty (ScopedSegment run head remaining target) := by
  have entry : (Trace.stateAt run head).entry.input.imageBase = run.a.imageBase := congrArg EntryInput.imageBase (Trace.entry run head)
  by_cases newline : i = 76
  · subst i
    let k := Newline.choice (Trace.stateAt run head).machine
    have covered := Newline.covered (Trace.stateAt run head).machine
    have kBound : k < 3 := covered.1
    have condition : Newline.Condition k (Trace.stateAt run head).machine := covered.2
    have control := Newline.source_control k kBound (Trace.stateAt run head) run.a.imageBase pair.sourcePC condition
    have located := Newline.located_path k kBound run.a.imageBase (Trace.stateAt run head) entry control.1
    obtain ⟨suffix,shape⟩ := consume run head remaining (Newline.old k) split located
    have all : run.instructions = head++Newline.old k++suffix := by
      rw [shape] at split
      simpa only [List.append_assoc] using split
    have result := Newline.step run head suffix target pair k kBound condition all
    have fields := Newline.exit_fields k kBound
    have positive : Newline.old k ≠ [] := by
      intro empty
      exact (Newline.path_bounds k kBound).1 (List.map_eq_nil_iff.mp empty)
    exact ⟨⟨⟨Newline.old k,positive,suffix,shape,Newline.new k,
      Newline.projected k kBound run.a.imageBase (Trace.stateAt run head) entry control.1,
      Newline.exit k,fields.1,Demand.next_boundary 76 bound outside (Newline.exit k) fields.2.1,result⟩,NewlineKept.path_reads run.a _ target (NewlineKept.newline_domain run head suffix target pair k kBound all),newline_stores run.a k kBound target⟩⟩
  · obtain ⟨m,start,verified⟩ := macro_at i special newline
    have pairM : Machine run m.start (Trace.stateAt run head) target := by rw [start]; exact pair
    obtain ⟨words,positive,located,projected,result⟩ := MacroData.step run m verified (Trace.stateAt run head) target entry pairM
    obtain ⟨suffix,shape⟩ := consume run head remaining words split located
    have fields := MacroData.interface m verified.checked
    have mBound : m.start < 4419 := by rw [start]; exact bound
    have mOutside : Demand.interior m.start = false := by rw [start]; exact outside
    have pure := verified.checked
    simp only [MacroData.regionCheck,Bool.and_eq_true,decide_eq_true_eq] at pure
    exact ⟨⟨⟨words,positive,suffix,shape,m.target,projected,m.stop,fields.bound,
      Demand.next_boundary m.start mBound mOutside m.stop fields.successor,result⟩,pure_path run.a m.target target pure.1.2,pure_stores run.a m.target target pure.1.2⟩⟩

theorem execute_domain (run : SShape.Run) (head remaining : List Instr) (target : FragmentV1Machine.State)
    (split : run.instructions = head++remaining) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (pair : Machine run i (Trace.stateAt run head) target) :
    Path run.a (SShape.project remaining (Trace.stateAt run head)) target := by
  cases hRemaining : remaining with
  | nil => trivial
  | cons word rest =>
    rw [hRemaining] at split
    by_cases special : Demand.special i = true
    · obtain ⟨certified⟩ := segment_domain run head (word::rest) target split i bound outside special pair
      let piece := certified.segment
      have sourceEq : Trace.stateAt run (head++piece.words) = Word.execute piece.words (Trace.stateAt run head) := by
        unfold Trace.stateAt
        rw [Word.execute_append]
      have nextSplit : run.instructions = (head++piece.words)++piece.suffix := by
        rw [piece.split] at split
        simpa only [List.append_assoc] using split
      have ready : Machine run piece.next (Trace.stateAt run (head++piece.words)) (Word.execute piece.emitted target) := by
        rw [sourceEq]
        exact piece.machine
      have result := execute_domain run (head++piece.words) piece.suffix (Word.execute piece.emitted target)
        nextSplit piece.next piece.bound piece.outside ready
      rw [sourceEq] at result
      rw [piece.split,SShape.project_append,piece.projected,path_append]
      exact ⟨certified.domain,result⟩
    · have normal : Demand.special i = false := Bool.eq_false_of_ne_true special
      have actual := Trace.instruction run head word rest split i bound pair.sourcePC
      subst word
      have first := ordinary_domain run head (SShape.Certificate.source i) rest split i bound outside normal target pair
      have emitted := (Demand.ordinary i bound outside normal).2.2
      rw [SShape.project,Trace.index run head i bound pair.sourcePC,emitted,path_append]
      refine ⟨⟨first,trivial⟩,?_⟩
      change Path run.a (SShape.project rest (Word.exec (SShape.Certificate.source i) (Trace.stateAt run head)))
        (Word.exec (SShape.Checker.relocated i) target)
      cases hRest : rest with
      | nil => trivial
      | cons next tail =>
        rw [hRest] at split
        obtain ⟨j,nextBound,nextPC⟩ := Trace.next_code run head (SShape.Certificate.source i) next tail split
        have advanced := ordinary_machine run head (SShape.Certificate.source i) (next::tail) split i j bound nextBound outside normal target pair nextPC
        have nextSplit : run.instructions = (head++[SShape.Certificate.source i])++next::tail := by
          simpa only [List.append_assoc,List.singleton_append] using split
        have ready : Machine run j (Trace.stateAt run (head++[SShape.Certificate.source i]))
            (Word.exec (SShape.Checker.relocated i) target) := by
          rw [Trace.snoc]
          exact advanced.1
        have result := execute_domain run (head++[SShape.Certificate.source i]) (next::tail)
          (Word.exec (SShape.Checker.relocated i) target) nextSplit j nextBound advanced.2 ready
        rw [Trace.snoc] at result
        exact result
termination_by remaining.length
decreasing_by
  · change piece.suffix.length < remaining.length
    have current := congrArg List.length hRemaining
    have nonzero : piece.words.length ≠ 0 := fun eq => piece.positive (List.eq_nil_of_length_eq_zero eq)
    have lengths := congrArg List.length piece.split
    simp only [List.length_cons,List.length_append] at lengths current
    omega
  · have current := congrArg List.length hRemaining
    have restLength := congrArg List.length hRest
    simp only [List.length_cons] at current restLength ⊢
    omega

theorem shaped_domain (run : SShape.Run) : Path run.a run.shaped run.target :=
  execute_domain run [] run.instructions run.target rfl 0 (by decide) (by decide) (Machine.initial run)

#print axioms shaped_domain
end Layout.Dscan.SlicePR.ShapedReads
