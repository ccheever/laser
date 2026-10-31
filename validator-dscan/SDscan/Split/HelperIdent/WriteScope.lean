import SDscan.Split.HelperIdent.TuneScope
import SShape.Split.Values.Proof
import SShape.Split.Safety.Source

/-! [inferred] The descriptor-home invariant needs only store provenance.
Read-only shape macros preserve this weaker monitor without a byte-value
premise about a target execution.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain real store origins through shape.
-/
namespace SDscan.Split.HelperIdent.WriteScope
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open SShape SShape.Split.Values MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

def Primitive (frame : Addr) (instruction : Instr) (s : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory false _ _ rn _ => if rn = 6 then True else
      ∀ event ∈ Lower.accesses instruction s.machine, FrameScope.Classified frame event
  | _ => True

def Path (frame : Addr) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | i::rest,s => Primitive frame i s ∧ Path frame rest (Word.exec i s)

theorem append (frame : Addr) (left right : List Instr) (s : FragmentV1Machine.State) :
    Path frame (left++right) s ↔ Path frame left s ∧ Path frame right (Word.execute left s) := by
  induction left generalizing s with
  | nil => simp [Path,Word.execute]
  | cons i rest ih => simp [Path,Word.execute,ih,and_assoc]

theorem readonly (frame : Addr) (code : List Instr) (s : FragmentV1Machine.State)
    (checked : code.all Scan.readOnly = true) : Path frame code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    refine ⟨?_,ih _ checked.2⟩
    cases i <;> try trivial
    case memory load size rt rn mode =>
      cases load with
      | true => trivial
      | false => simp [Scan.readOnly] at checked

theorem weaken (frame : Addr) (code : List Instr) (s : FragmentV1Machine.State)
    (scope : FrameScope.Path frame code s) :
    Path frame code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    refine ⟨?_,ih _ scope.2⟩
    cases i <;> try trivial
    case memory load size rt rn mode =>
      cases load with
      | true => trivial
      | false =>
        by_cases base : rn = 6
        · subst rn; trivial
        · simp only [Primitive,base,↓reduceIte]
          have primitive := scope.1
          unfold FrameScope.Primitive at primitive
          split at primitive
          · rename_i equal
            exact False.elim (base (Instr.memory.inj equal).2.2.2.1)
          · exact primitive

theorem regular (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (bound : index < 4419) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (scope : Primitive run.a.frames (Certificate.source index) source) :
    Primitive run.a.frames (Checker.relocated index) target := by
  generalize actual : Certificate.source index = i at scope
  unfold Checker.relocated
  rw [actual]
  cases i <;> try trivial
  case memory load size rt rn mode =>
    cases load with
    | true => trivial
    | false =>
      by_cases base : rn = 6
      · subst rn; trivial
      · simp only [Primitive,base] at scope ⊢
        have addresses := (memory_operands run index source target bound equal false size rt rn mode actual).1
        intro event member
        simp only [Lower.accesses,List.mem_singleton] at member
        subst event
        rw [←addresses]
        exact scope _ (List.mem_singleton_self _)
  case adr page rd off => cases page <;> trivial

 theorem pure_readonly (code : List Instr) (checked : code.all PureCases.eligible = true) :
    code.all Scan.readOnly = true := by
  apply List.all_eq_true.mpr
  intro i member
  have eligible := List.all_eq_true.mp checked i member
  cases i <;> first | rfl | contradiction

 theorem special_chunk (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (atBoundary : boundary index = true) (changed : special index = true)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (code : List Instr) (located : Word.Located STune.tunedImage code source)
    (returned : (Word.execute code source).machine.pc = run.target.machine.x 30)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) code source) :
    ∃ next left right, Chunk run next left right source target ∧ right.all Scan.readOnly = true := by
  have pureMacro (number : Nat) (nb : number < 4) (same : index = macroStart number) :
      ∃ next left right, Chunk run next left right source target ∧ right.all Scan.readOnly = true := by
    subst index
    have actual := macro_step run number nb source target pair equal
    have facts := macro_facts number (choose (source.machine.x (macroSrc number))) nb (choose_bound _)
    refine ⟨macroStop number,instructions (plan number (choose (source.machine.x (macroSrc number)))),targetCode number,
      ⟨?_,actual.located,actual.projection,facts.stopBound,facts.boundary,actual.pair,actual.live⟩,pure_readonly _ facts.targetPure⟩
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
      ⟨?_,actual.located,actual.projection,facts.bound,facts.boundary,actual.pair,actual.live⟩,facts.targetRO⟩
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
    (scope : Path run.a.frames code source) :
    Path run.a.frames (project code source) target := by
  induction fuel using Nat.strongRecOn generalizing code source target index with
  | ind fuel ih =>
    have consume (next : Nat) (left right : List Instr) (chunk : Chunk run next left right source target)
        (first : Path run.a.frames right target) :
        Path run.a.frames (project code source) target := by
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
      have tailScope := ((append run.a.frames left rest source).mp (by rw [←split]; exact scope)).2
      have tailReturned : (Word.execute rest (Word.execute left source)).machine.pc = run.target.machine.x 30 := by
        rw [←Word.execute_append,←split]
        exact returned
      have tail := ih rest.length decrease rest (Word.execute left source) (Word.execute right target) next
        (Nat.le_refl _) chunk.bound chunk.boundary chunk.pair chunk.live tailLocated tailSafe tailMonitor tailReturned tailScope
      rw [split,project_append,chunk.projection,append]
      exact ⟨first,tail⟩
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
          · exact ⟨regular run index source target bound equal scope.1,trivial⟩
        · have empty := at_host_empty run rest (Word.exec (Certificate.source index) source) pair.sourceEntry root.1.2.1 located.2
          subst rest
          simp only [project,List.append_nil,Word.execute]
          rw [pair_source_index run index source target pair bound,((site_facts index bound).ordinary ordinary).2]
          exact ⟨regular run index source target bound equal scope.1,trivial⟩
    · have changed : special index = true := by
        cases found : special index with
        | false => exact False.elim (ordinary found)
        | true => rfl
      obtain ⟨next,left,right,chunk,readOnly⟩ := special_chunk run index source target pair bound atBoundary changed equal code located returned monitor
      exact consume next left right chunk (readonly _ _ target readOnly)


theorem shaped (run : SShape.Run) : Path run.a.frames run.shaped run.target := by
  have source := FrameScope.shape_source run
  have scope := weaken run.a.frames run.instructions (SShape.Reference.state run.a run.target) source
  exact trace run run.instructions.length run.instructions (SShape.Reference.state run.a run.target) run.target 0
    (Nat.le_refl _) (by decide) (by decide +kernel) (initial_machine run) (initial_live run)
    run.located run.safe (Monitor.source_path run) run.returned scope

#print axioms shaped
end SDscan.Split.HelperIdent.WriteScope
