import SDscan.Split.HelperIdent.ReadScope

/-! [inferred] Preserve private-frame exclusion and non-frame read domains
through every actual shape chunk. The already closed value cursor supplies
addresses and control; this monitor adds no premise to the frozen row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain both pointer provenance and actual read domains.
-/
namespace SDscan.Split.HelperIdent.ShapeScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape SShape.Split.Values MacroPaths Scan
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

def Output (a : EntryInput) (code : List Instr) (s : FragmentV1Machine.State) : Prop :=
  FrameScope.Path a.frames code s ∧ ReadScope.Path a code s

theorem append (a : EntryInput) (left right : List Instr) (s : FragmentV1Machine.State) :
    Output a (left++right) s ↔ Output a left s ∧ Output a right (Word.execute left s) := by
  unfold Output
  rw [FrameScope.append,ReadScope.append]
  constructor
  · rintro ⟨⟨first,rest⟩,⟨other,tail⟩⟩; exact ⟨⟨first,other⟩,rest,tail⟩
  · rintro ⟨⟨first,other⟩,rest,tail⟩; exact ⟨⟨first,rest⟩,other,tail⟩

 theorem pure (a : EntryInput) (code : List Instr) (s : FragmentV1Machine.State)
    (eligible : code.all PureCases.eligible = true) : Output a code s := by
  induction code generalizing s with
  | nil => exact ⟨trivial,trivial⟩
  | cons i rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at eligible
    have tail := ih (Word.exec i s) eligible.2
    have none : Lower.accesses i s.machine = [] := by cases i <;> first | rfl | (simp [PureCases.eligible] at eligible)
    refine ⟨⟨FrameScope.no_events _ _ _ none,tail.1⟩,?_,tail.2⟩
    cases i <;> first | trivial | (simp [PureCases.eligible] at eligible)

 theorem regular (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (bound : index < 4419) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (scope : FrameScope.Primitive run.a.frames (Certificate.source index) source)
    (footprint : Monitor.Footprint run.a (Certificate.source index) source) :
    Output run.a [Checker.relocated index] target := by
  have frame : FrameScope.Primitive run.a.frames (Checker.relocated index) target := by
    generalize actual : Certificate.source index = i at scope
    unfold Checker.relocated
    rw [actual]
    cases i <;> try (apply FrameScope.no_events; rfl)
    case memory load size rt rn mode =>
      by_cases base : rn = 6
      · subst rn; trivial
      · have addresses := (memory_operands run index source target bound equal load size rt rn mode actual).1
        have events : ∀ event ∈ Lower.accesses (.memory load size rt rn mode) source.machine,
            FrameScope.Classified run.a.frames event := by
          unfold FrameScope.Primitive at scope
          split at scope
          · rename_i same
            exact False.elim (base (Instr.memory.inj same).2.2.2.1)
          · exact scope
        apply FrameScope.primitive_of_events
        intro event member
        simp only [Lower.accesses,List.mem_singleton] at member
        subst event
        rw [←addresses]
        exact events _ (List.mem_singleton_self _)
    case pair =>
      have form := (site_facts index bound).form
      rw [actual] at form
      simp [STune.Split.Values.instructionForm,STune.Split.Values.scalarForm,SPromote.Static.effects] at form
    case literal =>
      have form := (site_facts index bound).form
      rw [actual] at form
      simp [STune.Split.Values.instructionForm,STune.Split.Values.scalarForm,SPromote.Static.effects] at form
    case adr page rd off => cases page <;> (apply FrameScope.no_events; rfl)
  have read : ReadScope.Primitive run.a (Checker.relocated index) target := by
    generalize actual : Certificate.source index = i at footprint
    unfold Checker.relocated
    rw [actual]
    cases i <;> try trivial
    case memory load size rt rn mode =>
      cases load with
      | false => trivial
      | true =>
        by_cases base : rn = 6
        · subst rn; trivial
        · have ordinary : rt ≠ 30 := by
            intro link
            have form := (site_facts index bound).form
            rw [actual,link] at form
            simp only [STune.Split.Values.instructionForm,↓reduceIte] at form
            cases mode <;> try contradiction
            exact base (of_decide_eq_true form).2.1
          have addresses := (memory_operands run index source target bound equal true size rt rn mode actual).1
          simp only [ReadScope.Primitive,base,↓reduceIte]
          simp only [Monitor.Footprint,STune.Split.Values.SourceReads.Primitive,ordinary,↓reduceIte] at footprint
          rw [←addresses]
          exact footprint.2 trivial
    case adr page rd off => cases page <;> trivial
  exact ⟨⟨frame,trivial⟩,read,trivial⟩

 theorem special_chunk (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (atBoundary : boundary index = true) (changed : special index = true)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (code : List Instr) (located : Word.Located STune.tunedImage code source)
    (returned : (Word.execute code source).machine.pc = run.target.machine.x 30)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) code source) :
    ∃ next left right, Chunk run next left right source target ∧
      (FrameScope.Path run.a.frames left source → Monitor.Path run.a (run.target.machine.x 30) left source → Output run.a right target) := by
  have pureMacro (number : Nat) (nb : number < 4) (same : index = macroStart number) :
      ∃ next left right, Chunk run next left right source target ∧
      (FrameScope.Path run.a.frames left source → Monitor.Path run.a (run.target.machine.x 30) left source → Output run.a right target) := by
    subst index
    have actual := macro_step run number nb source target pair equal
    have facts := macro_facts number (choose (source.machine.x (macroSrc number))) nb (choose_bound _)
    refine ⟨macroStop number,instructions (plan number (choose (source.machine.x (macroSrc number)))),targetCode number,
      ⟨?_,actual.located,actual.projection,facts.stopBound,facts.boundary,actual.pair,actual.live⟩,fun _ _ => pure _ _ target facts.targetPure⟩
    intro empty
    have same := List.map_eq_nil_iff.mp empty
    have nonempty := facts.nonempty
    rw [same] at nonempty
    contradiction
  have sites := special_boundary index bound atBoundary changed
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at sites
  rcases sites with root | first | second | third | fourth
  · subst index
    obtain ⟨mode,mb,actual⟩ := Scan.step run source target pair equal code located returned monitor
    have facts := Scan.facts mode mb
    refine ⟨Scan.stopIndex mode,instructions (Scan.sourcePlan mode),instructions (Scan.targetPlan mode),
      ⟨?_,actual.located,actual.projection,facts.bound,facts.boundary,actual.pair,actual.live⟩,(fun scope monitor => ⟨FrameScope.scan_scope run mode mb source target pair equal scope,
        ReadScope.scan_scope run mode mb source target pair equal monitor⟩)⟩
    intro empty
    have same := List.map_eq_nil_iff.mp empty
    have nonempty := facts.nonempty
    rw [same] at nonempty
    contradiction
  · exact pureMacro 0 (by decide) first
  · exact pureMacro 1 (by decide) second
  · exact pureMacro 2 (by decide) third
  · exact pureMacro 3 (by decide) fourth

 theorem trace (run : SShape.Run) (fuel : Nat) (code : List Instr)
    (source target : FragmentV1Machine.State) (index : Nat)
    (length : code.length ≤ fuel) (bound : index < 4419) (atBoundary : boundary index = true)
    (pair : MachinePair run index source target) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (located : Word.Located STune.tunedImage code source) (safe : Word.Safe code source)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) code source)
    (returned : (Word.execute code source).machine.pc = run.target.machine.x 30)
    (scope : FrameScope.Path run.a.frames code source) :
    Output run.a (project code source) target := by
  induction fuel using Nat.strongRecOn generalizing code source target index with
  | ind fuel ih =>
    have consume (next : Nat) (left right : List Instr) (chunk : Chunk run next left right source target)
        (first : FrameScope.Path run.a.frames left source → Monitor.Path run.a (run.target.machine.x 30) left source → Output run.a right target) :
        Output run.a (project code source) target := by
      have entry : source.entry.input.imageBase = run.a.imageBase := by rw [pair.sourceEntry]; rfl
      have outside (position : Nat) (inside : position < STune.tunedImage.intentions.length) :
          source.entry.input.imageBase+BitVec.ofNat 64 (4*position) ≠ run.target.machine.x 30 := by
        rw [entry]
        apply host_outside run position
        rw [STune.DecodeFacts.instruction_count] at inside
        omega
      obtain ⟨rest,split⟩ := returning_prefix STune.tunedImage (run.target.machine.x 30) left code source
        (by rw [STune.DecodeFacts.instruction_count]; decide) outside chunk.located located returned
      have decrease : rest.length < fuel := by
        have positive : 0 < left.length := List.length_pos_iff.mpr chunk.nonempty
        rw [split,List.length_append] at length
        omega
      have tailLocated := ((Word.located_append STune.tunedImage left rest source).mp (by rw [←split]; exact located)).2
      have tailSafe := ((Word.safe_append left rest source).mp (by rw [←split]; exact safe)).2
      have tailMonitor := ((Monitor.append run.a (run.target.machine.x 30) left rest source).mp
        (by rw [←split]; exact monitor)).2
      have prefixScope := (FrameScope.append run.a.frames left rest source).mp (by rw [←split]; exact scope)
      have tailScope := prefixScope.2
      have prefixMonitor := (Monitor.append run.a (run.target.machine.x 30) left rest source).mp (by rw [←split]; exact monitor)
      have tailReturned : (Word.execute rest (Word.execute left source)).machine.pc = run.target.machine.x 30 := by
        rw [←Word.execute_append,←split]
        exact returned
      have tail := ih rest.length decrease rest (Word.execute left source) (Word.execute right target) next
        (Nat.le_refl _) chunk.bound chunk.boundary chunk.pair chunk.live tailLocated tailSafe tailMonitor tailReturned tailScope
      rw [split,project_append,chunk.projection,append]
      exact ⟨first prefixScope.1 prefixMonitor.1,tail⟩
    by_cases ordinary : special index = false
    · cases code with
      | nil =>
        exact False.elim (host_outside run index (by omega) (pair.sourcePC.symm.trans returned))
      | cons instruction rest =>
        have actual := source_instruction run index source target pair bound instruction located.1
        subst instruction
        rcases regular_step run index source target pair bound ordinary atBoundary equal safe.1 ⟨monitor.1,monitor.2.1⟩ with next | root
        · obtain ⟨next,nextBound,nextBoundary,nextPair,nextLive⟩ := next
          apply consume next [Certificate.source index] [Checker.relocated index]
          · refine ⟨by simp,⟨located.1,trivial⟩,?_,nextBound,nextBoundary,nextPair,nextLive⟩
            simp only [project,project,List.append_nil]
            rw [pair_source_index run index source target pair bound,((site_facts index bound).ordinary ordinary).2]
          · exact fun scope monitor => regular run index source target bound equal scope.1 monitor.1
        · have empty := at_host_empty run rest (Word.exec (Certificate.source index) source) pair.sourceEntry root.1.2.1 located.2
          subst rest
          simp only [project,List.append_nil,Word.execute]
          rw [pair_source_index run index source target pair bound,((site_facts index bound).ordinary ordinary).2]
          exact regular run index source target bound equal scope.1 monitor.1
    · have changed : special index = true := by
        cases found : special index with
        | false => exact False.elim (ordinary found)
        | true => rfl
      obtain ⟨next,left,right,chunk,transfer⟩ := special_chunk run index source target pair bound atBoundary changed equal code located returned monitor
      exact consume next left right chunk transfer


theorem shaped (run : SShape.Run) : Output run.a run.shaped run.target := by
  have scope := FrameScope.shape_source run
  exact trace run run.instructions.length run.instructions (SShape.Reference.state run.a run.target) run.target 0
    (Nat.le_refl _) (by decide) (by decide +kernel) (initial_machine run) (initial_live run)
    run.located run.safe (Monitor.source_path run) run.returned scope

#print axioms shaped
end SDscan.Split.HelperIdent.ShapeScope
