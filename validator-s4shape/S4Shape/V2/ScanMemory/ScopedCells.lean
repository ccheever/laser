import S4Shape.V2.ScanMemory.CellOperations

-- @ref LLP 0002.003#118-s4-the-route — replay allocation and borrowed cells inside the scan scope, protecting every older external cell.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def scopeAllowed (base : Config) (cell : Nat) : Prop :=
  base.state.nextCell ≤ cell ∨ ∃ b ∈ base.frame.bindings, b.cell = cell

structure TrackedCells (base current : Config) (prefix_ : List Caller) : Prop where
  callers : current.callers = prefix_ ++ base.callers
  frames : FrameScope base.frame current.frame prefix_
  bounds : ∀ frame ∈ current.frame :: prefix_.map (·.frame),
    FrameCells (fun cell => cell < current.state.nextCell) frame
  allowed : ∀ frame ∈ current.frame :: prefix_.map (·.frame), FrameCells (scopeAllowed base) frame
  counter : base.state.nextCell ≤ current.state.nextCell
  fresh : ∀ cell, current.state.nextCell ≤ cell → current.state.cells cell = none
  outside : CellDelta (scopeAllowed base) base.state current.state

theorem TrackedCells.refl (bounds : FrameCells (fun cell => cell < c.state.nextCell) c.frame)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none) : TrackedCells c c [] := by
  refine ⟨rfl,.root,?_,?_,Nat.le_refl _,fresh,.refl _ _⟩
  · intro frame member
    have eq : frame = c.frame := List.mem_singleton.mp member
    exact eq ▸ bounds
  · intro frame member b binding
    have eq : frame = c.frame := List.mem_singleton.mp member
    subst frame
    exact Or.inr ⟨b,binding,rfl⟩

theorem TrackedCells.ordinary (tracked : TrackedCells base c prefix_)
    (transfer : ¬ FrameTransfer c) (next : step p c = .next t) : TrackedCells base t prefix_ := by
  obtain ⟨frame,callers,counter⟩ := Statements.preserves_frame transfer next
  have preserved := ordinary_cells (tracked.allowed _ (by simp)) transfer next
  have bounded := ordinary_cells (tracked.bounds _ (by simp)) transfer next
  refine ⟨callers.trans tracked.callers,frame ▸ tracked.frames,?_,?_,?_,?_,tracked.outside.trans preserved⟩
  · simpa only [frame,counter] using tracked.bounds
  · simpa only [frame] using tracked.allowed
  · simpa only [counter] using tracked.counter
  · intro cell high
    have oldHigh : c.state.nextCell ≤ cell := by simpa only [counter] using high
    exact (bounded cell (by omega)).trans (tracked.fresh cell oldHigh)

theorem TrackedCells.call (tracked : TrackedCells base c prefix_)
    (prepared : prepareCall p {c with todo := tasks} dst name args = .ok t) :
    TrackedCells base t (⟨c.frame,tasks,dst⟩ :: prefix_) := by
  obtain ⟨_,_,_,fn,_,counter,_,_,_,callers⟩ := Frames.prepareCall_preserves p _ t dst name args prepared
  change t.state.nextCell = c.state.nextCell + fn.locals.length at counter
  have grows : c.state.nextCell ≤ t.state.nextCell := by rw [counter]; omega
  have allowed := prepareCall_cells prepared (tracked.allowed _ (by simp))
    (fun cell lower _ => Or.inl (Nat.le_trans tracked.counter lower))
  have bounded := prepareCall_cells prepared
    (allowed := fun cell => cell < t.state.nextCell)
    (fun b member => Nat.lt_of_lt_of_le (tracked.bounds _ (by simp) b member) grows)
    (fun _ _ upper => upper)
  refine ⟨?_,.push tracked.frames,?_,?_,Nat.le_trans tracked.counter grows,?_,tracked.outside.trans allowed.2⟩
  · simp only [callers,tracked.callers,List.cons_append]
  · intro frame member
    rcases List.mem_cons.mp member with rfl | member
    · exact bounded.1
    · intro b binding
      have old : frame ∈ c.frame :: prefix_.map (·.frame) := by simpa only [List.map_cons] using member
      exact Nat.lt_of_lt_of_le (tracked.bounds frame old b binding) grows
  · intro frame member
    rcases List.mem_cons.mp member with rfl | member
    · exact allowed.1
    · exact tracked.allowed frame (by simpa only [List.map_cons] using member)
  · intro cell high
    exact (bounded.2 cell (by omega)).trans (tracked.fresh cell (Nat.le_trans grows high))

theorem TrackedCells.returned (tracked : TrackedCells base c (caller :: prefix_))
    (returned : returnValues {c with todo := tasks} vs = .ok (.next t)) : TrackedCells base t prefix_ := by
  obtain ⟨actual,older,scope,_,_,assigned,frame,todo,callers⟩ := Frames.returnValues_next _ t vs returned
  have eq : actual = caller ∧ older = prefix_ ++ base.callers :=
    List.cons.inj (scope.symm.trans tracked.callers)
  obtain ⟨rfl,rfl⟩ := eq
  have counter := (Frames.assignValues_preserves actual.frame c.state t.state actual.destinations vs assigned).2.2.2
  have allowed := assignValues_delta (tracked.allowed actual.frame (by simp)) assigned
  have bounded := assignValues_delta (tracked.bounds actual.frame (by simp)) assigned
  refine ⟨callers,frame ▸ tracked.frames.pop,?_,?_,?_,?_,tracked.outside.trans allowed⟩
  · intro f member
    rw [counter]
    apply tracked.bounds f
    rcases List.mem_cons.mp member with rfl | member
    · simp [frame]
    · exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ member)
  · intro f member
    apply tracked.allowed f
    rcases List.mem_cons.mp member with rfl | member
    · simp [frame]
    · exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ member)
  · simpa only [counter] using tracked.counter
  · intro cell high
    have oldHigh : c.state.nextCell ≤ cell := by simpa only [counter] using high
    exact (bounded cell (by omega)).trans (tracked.fresh cell oldHigh)

theorem path_cells (tracked : TrackedCells base c prefix_) (nonvoid : base.frame.results ≠ [])
    (path : Steps p n c t) (scope : t.callers = base.callers) : ∃ tail, TrackedCells base t tail := by
  induction path generalizing prefix_ with
  | refl => exact ⟨prefix_,tracked⟩
  | @cons c middle n t next path ih =>
    suffices ∃ tail, TrackedCells base middle tail by
      obtain ⟨tail,tracked⟩ := this
      exact ih tracked scope
    by_cases transfer : FrameTransfer c
    · cases Frames.sourceTransfer p c middle transfer next with
      | call dst name args site rest tasks prepared => exact ⟨_,tracked.call prepared⟩
      | returned es vs rest tasks evaluated returned =>
        cases prefix_ with
        | nil => exact False.elim (ControlOrder.return_barrier tasks next path (scope.trans tracked.callers.symm))
        | cons caller prefix_ => exact ⟨_,tracked.returned returned⟩
      | implicit tasks void returned =>
        cases prefix_ with
        | nil =>
          have frame := tracked.frames.empty
          exact False.elim (nonvoid ((congrArg Frame.results frame).symm.trans void))
        | cons caller prefix_ => exact ⟨_,tracked.returned returned⟩
    · exact ⟨_,tracked.ordinary transfer next⟩

theorem segment_cells (segment : Segment p stmt c .returned vs t n)
    (nonvoid : c.frame.results ≠ [])
    (bounds : FrameCells (fun cell => cell < c.state.nextCell) c.frame)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none) :
    (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
    (∀ cell, cell < c.state.nextCell → (∀ b ∈ c.frame.bindings, b.cell ≠ cell) →
      t.state.cells cell = c.state.cells cell) := by
  have scope : t.callers = c.callers := by cases segment <;> assumption
  obtain ⟨tail,tracked⟩ := path_cells
    (TrackedCells.refl (c := {c with todo := .stmt stmt :: c.todo}) bounds fresh) nonvoid segment.path scope
  refine ⟨tracked.fresh,?_⟩
  intro cell old outside
  apply tracked.outside cell
  rintro (later | ⟨b,member,equal⟩)
  · exact Nat.not_le_of_gt old later
  · exact outside b member equal

theorem variant_cells (entries : EntryPair LaserFragment.fn_934 shapeScan visible c d)
    (runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d) :
    (∀ cell, runs.variantExit.state.nextCell ≤ cell → runs.variantExit.state.cells cell = none) ∧
    (∀ cell, cell < d.state.nextCell → (∀ b ∈ d.frame.bindings, b.cell ≠ cell) →
      runs.variantExit.state.cells cell = d.state.cells cell) := by
  apply segment_cells runs.variantRun
  · rw [entries.variantReady.2.1]; decide
  · intro b member
    exact (entries.variantReady.2.2.2.2.1 b member).1
  · exact entries.variantReady.2.2.2.2.2.2.2.2.1

#print axioms segment_cells
#print axioms variant_cells
end S4Shape.V2.ScanMemory
