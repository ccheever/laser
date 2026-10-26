import S4Shape.V2.Prep.SourcePrepared

-- @ref LLP 0002.003#118-s4-the-route — an allocating source call cannot be hidden inside a scalar prefix that preserves nextCell.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false

 theorem no_call_inside_no_allocation
    (path : Steps p total initial checkpoint)
    (allocation : checkpoint.state.nextCell = initial.state.nextCell)
    (prefix_ : Steps p count initial c) (before : count < total)
    (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (lookup : p.function name = .ok fn) (positive : 0 < fn.locals.length) : False := by
  have suffix := cancel_prefix prefix_ path (Nat.le_of_lt before)
  obtain ⟨after_,first⟩ := next_of_steps_positive (by omega) suffix
  have tail := cancel_prefix (Steps.single first) suffix (by omega)
  have low := steps_nextCell_mono prefix_
  have high := steps_nextCell_mono tail
  have transfer : FrameTransfer c := by simp only [FrameTransfer,pending]
  cases Frames.sourceTransfer p c after_ transfer first with
  | call dst' name' args' site' rest' todo prepared =>
    have heads := List.cons.inj (pending.symm.trans todo)
    cases heads.1
    cases heads.2
    obtain ⟨_,_,_,called,found,cells,_,_,_,_⟩ := Frames.prepareCall_preserves p {c with todo := rest} _ dst name args prepared
    rw [lookup] at found
    cases found
    change after_.state.nextCell = c.state.nextCell+fn.locals.length at cells
    omega
  | returned es values tail todo evaluated returned => cases (List.cons.inj (pending.symm.trans todo)).1
  | implicit todo void returned => simp only [pending,List.cons_ne_nil] at todo

 theorem no_emit_inside_no_allocation
    (path : Steps lexerS3 total initial checkpoint)
    (allocation : checkpoint.state.nextCell = initial.state.nextCell)
    (prefix_ : Steps lexerS3 count initial c) (before : count < total)
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest) : False :=
  no_call_inside_no_allocation path allocation prefix_ before pending
    (show lexerS3.function "emit" = .ok LaserFragment.fn_933 from rfl) (by decide)

 theorem call_facts_at_no_allocation_checkpoint {facts : Config → Prop}
    (path : Steps p total initial checkpoint)
    (allocation : checkpoint.state.nextCell = initial.state.nextCell)
    (admitted : facts checkpoint)
    (prefix_ : Steps p count initial c) (before : count ≤ total)
    (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (lookup : p.function name = .ok fn) (positive : 0 < fn.locals.length) : facts c := by
  have equal : count = total := by
    by_cases different : count = total
    · exact different
    · exact False.elim (no_call_inside_no_allocation path allocation prefix_ (by omega) pending lookup positive)
  have prefix' : Steps p total initial c := by simpa only [equal] using prefix_
  have suffix := cancel_prefix path prefix' (Nat.le_refl total)
  have zero : Steps p 0 checkpoint c := by simpa only [Nat.sub_self] using suffix
  cases zero
  exact admitted

 theorem allocating_calls_same_no_allocation_epoch
    (path : Steps p total initial checkpoint)
    (allocation : checkpoint.state.nextCell = initial.state.nextCell)
    (checkpointPending : checkpoint.todo = .stmt (.call dst0 name args0 site0) :: rest0)
    (prefix_ : Steps p count initial c)
    (currentAllocation : c.state.nextCell = initial.state.nextCell)
    (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (lookup : p.function name = .ok fn) (positive : 0 < fn.locals.length) : c = checkpoint := by
  by_cases before : count ≤ total
  · exact call_facts_at_no_allocation_checkpoint (facts := fun current => current = checkpoint)
      path allocation rfl prefix_ before pending lookup positive
  · exact False.elim (no_call_inside_no_allocation prefix_ currentAllocation path (by omega) checkpointPending lookup positive)

#print axioms no_call_inside_no_allocation
#print axioms no_emit_inside_no_allocation
#print axioms call_facts_at_no_allocation_checkpoint
#print axioms allocating_calls_same_no_allocation_epoch
end S4Shape.Callee
