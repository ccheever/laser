import STune.Split.Safety.Graph
import STune.Split.Safety.Source

/-! [inferred] Induct on the actual promoted antecedent. The closed clean
traversal identifies each contextual row and optional clean word; the frozen
second projection executes exactly its optional tuned word. The only callback
below is the local machine-semantics obligation discharged by the row modules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — lift local safety to the exact fixed target instruction list.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks SClean.Links.proposal
  SClean.Position.source SClean.Position.target SClean.Position.point SClean.Position.kept

def RowSound (run : Run) (old : SClean.Split.Run) : Prop :=
  ∀ (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (before : Replay.State) (values : Replay.Pair) (oldValues : SClean.Symbolic.Pair),
    SClean.Split.Control.RowInvariant old cursor sources source → Active run cursor before source target →
    OptionalSafe (Local.sourceOption cursor.index) source →
    Replay.prior cursor.index (Replay.interpret before) = true →
    Replay.step cursor.block.context cursor.index (Replay.interpret before) = some values →
    SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some oldValues →
    RawResult run cursor values source target

theorem optional_safe (instruction : Option Instr) (state : FragmentV1Machine.State) :
    Word.Safe instruction.toList state ↔ OptionalSafe instruction state := by
  cases instruction with
  | none => simp [OptionalSafe,Word.Safe]
  | some instruction =>
    constructor
    · intro safe candidate member
      cases List.mem_singleton.mp member
      exact safe.1
    · intro safe
      exact ⟨safe instruction (by simp),trivial⟩

theorem source_nextTarget (cursor : Cursor) (source : FragmentV1Machine.State) :
    sourceStep cursor source = SClean.Split.Control.nextTarget cursor source := by
  have same : Local.sourceOption cursor.index = SClean.Split.Control.selected cursor.index := rfl
  unfold sourceStep SClean.Split.Control.nextTarget
  rw [same]
  cases SClean.Split.Control.selected cursor.index <;> rfl

theorem trace (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a) (rows : RowSound run old)
    (instructions : List Instr) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (heap : SClean.Split.Control.Heap old sources source)
    (state : JointActive run old sources source target ∨ SClean.Split.Control.Finished old sources source)
    (located : Word.Located SPromote.promotedImage instructions (sources (SClean.Split.Control.anchor old)))
    (cleanSafe : Word.Safe (SClean.Split.project instructions (sources (SClean.Split.Control.anchor old))) source) :
    Word.Safe (project (SClean.Split.project instructions (sources (SClean.Split.Control.anchor old))) source) target := by
  induction instructions generalizing sources source target with
  | nil => trivial
  | cons instruction rest ih =>
    rcases state with active | finished
    · obtain ⟨cursor,before,invariant,active⟩ := active
      have actual := SClean.Split.Control.source_current old (SClean.Split.Control.anchor old) (sources (SClean.Split.Control.anchor old))
        cursor.index cursor.bounds.2.2 (heap.certified (SClean.Split.Control.anchor old)).1
        (invariant.pcs.1 (SClean.Split.Control.anchor old)) instruction located.1
      subst instruction
      have clean := cleanSafe
      rw [SClean.Split.Control.project_head old cursor sources source invariant rest,Word.safe_append,
        SClean.Split.Control.optional_execute] at clean
      have sourceSafe : OptionalSafe (Local.sourceOption cursor.index) source := (optional_safe _ _).mp clean.1
      obtain ⟨after,checked,reached⟩ := cursor.replay_next before active.reached
      obtain ⟨prior,values,accepted,reified⟩ := Replay.rowStep_values cursor.block cursor.offset before after checked
      obtain ⟨oldAfter,oldChecked,oldReached⟩ := cursor.step
      obtain ⟨oldValues,oldAccepted,_oldReified⟩ := cursor.symbolic_step oldAfter oldChecked
      have raw := rows cursor sources source target before values oldValues invariant active sourceSafe prior accepted oldAccepted
      have result : RowResult run cursor after source target := by
        rw [reified]
        exact reify_result run cursor values source target raw
      have oldResult := SClean.Split.Control.row old cursor sources source invariant oldAfter oldChecked
      have next := graph_advance run old sameInput cursor sources source target before after invariant active oldAfter oldReached oldResult reached result
      have tail := ih (SClean.Split.Control.nextSources cursor sources) (sourceStep cursor source) (targetStep cursor target)
        oldResult.heap next located.2 clean.2
      rw [project_head old cursor sources source invariant rest]
      apply (Word.safe_append _ _ target).mpr
      refine ⟨(optional_safe _ _).mpr result.safe,?_⟩
      rw [optional_execute,←source_nextTarget cursor source]
      exact tail

    · exact False.elim (SClean.Split.Control.host_unlocated old sources source heap (finished.1 (SClean.Split.Control.anchor old)) instruction located.1)

theorem initial_scalar_view (run : Run) (q : Nat) (bound : q < 34) :
    SClean.Interpretation.view run.a.frames (Reference.state run.a run.target).machine q =
      SClean.Interpretation.view run.a.frames run.target.machine q := by
  unfold SClean.Interpretation.view SPromote.WordView.view
  by_cases stack : q = 33
  · simp only [stack,↓reduceIte]
    rfl
  · simp only [stack,↓reduceIte]
    by_cases physical : q < 31
    · simp only [physical,↓reduceDIte]
      rfl
    · by_cases flags : q = 32
      · simp only [physical,↓reduceDIte,flags,↓reduceIte]
        rfl
      · simp [physical,flags,show ¬100000 ≤ q by omega]

theorem initial_joint (run : Run) (old : SClean.Split.Run)
    (sameInput : old.a = run.a) (sameState : old.target = Reference.state run.a run.target) :
    JointActive run old (SClean.Split.Control.reference old) old.target run.target := by
  have starts : SClean.Flow.starts 0 0 = true := by
    have checked := SClean.FlowFacts00.initial
    simp only [SClean.Flow.initial,Bool.and_eq_true] at checked
    exact checked.1
  obtain ⟨rawCursor,context,index,zero,initial⟩ := SClean.Split.Control.cursor_at 0 0 starts
  let cursor : Cursor := rawCursor
  have oldInvariant : SClean.Split.Control.RowInvariant old cursor (SClean.Split.Control.reference old) old.target := by
    refine ⟨SClean.Split.Control.initial_heap old,?_,?_,
      cursor.entry_meaning zero initial old _ _ (SClean.Split.Control.initial_heap old) (SClean.Split.Control.initial_live old _)⟩
    · rw [index]; exact SClean.Split.Control.initial_pcs old
    · rw [context,index]; exact SClean.Split.Control.initial_origins old
  have startIndex : cursor.block.start = 0 := by
    change cursor.block.start+cursor.offset = 0 at index
    rw [zero] at index
    omega
  have root := cursor.replay.2.1
  rw [startIndex,if_pos rfl] at root
  have claims : (Local.tuneBlock cursor.block).claims = [] := by
    have empty := (Bool.and_eq_true_iff.mp root).1
    cases found : (Local.tuneBlock cursor.block).claims with
    | nil => rfl
    | cons _ _ => rw [found] at empty; contradiction
  have start : Start run.a cursor.block old.target.machine run.target.machine := by
    refine ⟨?_,?_,?_,?_⟩
    · rw [sameState]
      rfl
    · intro q sourceMember _targetMember _valid
      have member : q ∈ cursor.demand.sourceLive := by simpa only [cursor,Cursor.demand,SClean.Split.Control.Cursor.index,zero,Nat.add_zero] using sourceMember
      rw [sameState]
      exact initial_scalar_view run q (cursor.source_bounds q member).1
    · intro _
      rw [sameState]
      rfl
    · intro claim member
      rw [claims] at member
      cases member
  refine ⟨cursor,Replay.reify (Replay.initial cursor.block),oldInvariant,?_,entry_values run cursor zero _ _ start,?_,?_,?_,?_⟩
  · rw [zero]
    rfl
  · rw [sameState]
    exact heap_initial run cursor.demand.memoryLive (fun cell member => (cursor.memory_bounds cell member).2.1)
  · change SClean.LinksSound.Holds (codeOrigin run) run.a.frames (SClean.Links.atRow cursor.block.context cursor.index) run.target.machine
    rw [context,index]
    exact SClean.InitialOrigins.holds _ _ _ rfl
  · change run.target.machine.pc = _
    rw [index,SClean.PositionFacts.root,Sound.root]
    have pc := run.entry.pc
    simpa [tunedImage] using pc
  · rw [sameState]
    rfl

end STune.Split.Safety
