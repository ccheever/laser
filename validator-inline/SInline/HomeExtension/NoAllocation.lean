import S4Shape.V2.RootJoint.CallsReadCallers

-- @ref LLP 0002.003#118-s4-the-route — a detached read-only path cannot enter a callee, since every admitted function allocates a positive frame.
namespace SInline.HomeExtension
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def PositiveFrames (p : Program) : Prop := ∀ name fn, p.function name = .ok fn → 0 < fn.locals.length

theorem no_transfer (positive : PositiveFrames p) (scope : c.callers = [])
    (next : step p c = .next t) (unchanged : t.state.nextCell = c.state.nextCell) : ¬ FrameTransfer c := by
  intro transfer
  cases Frames.sourceTransfer p c t transfer next with
  | call dst name args site rest pending prepared =>
    obtain ⟨_,_,_,fn,lookup,allocated,_⟩ := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
    have grows := positive name fn lookup
    change t.state.nextCell = c.state.nextCell+fn.locals.length at allocated
    omega
  | returned es values rest pending evaluated returned =>
    obtain ⟨caller,older,stack,_⟩ := Frames.returnValues_next _ t values returned
    change c.callers = caller :: older at stack
    rw [scope] at stack
    cases stack
  | implicit pending void returned =>
    obtain ⟨caller,older,stack,_⟩ := Frames.returnValues_next _ t [] returned
    rw [scope] at stack
    cases stack

theorem no_transfer_through (positive : PositiveFrames p) (scope : c.callers = [])
    (path : Steps p n c t) (unchanged : t.state.nextCell = c.state.nextCell) : NoTransferThrough p n c := by
  induction path with
  | refl => intro k middle bound before; omega
  | @cons c middle n t first tail ih =>
    have lower := step_nextCell_mono first
    have upper := steps_nextCell_mono tail
    have equal : middle.state.nextCell = c.state.nextCell := by omega
    have plain := no_transfer positive scope first equal
    have metadata := Statements.preserves_frame plain first
    have rest := ih (metadata.2.1.trans scope) (by omega)
    intro k before bound prefix_
    cases k with
    | zero => cases prefix_; exact plain
    | succ k =>
      cases prefix_ with
      | cons other prefix_ =>
        have same := Transition.next.inj (other.symm.trans first)
        subst_vars
        exact rest k before (by omega) prefix_

 theorem caller_length_step (positive : PositiveFrames p)
    (next : step p c = .next t) (unchanged : t.state.nextCell = c.state.nextCell) :
    t.callers.length ≤ c.callers.length := by
   by_cases transfer : FrameTransfer c
   · cases Frames.sourceTransfer p c t transfer next with
     | call dst name args site rest pending prepared =>
       obtain ⟨_,_,_,fn,lookup,allocated,_⟩ := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
       have grows := positive name fn lookup
       change t.state.nextCell = c.state.nextCell+fn.locals.length at allocated
       omega
     | returned es values rest pending evaluated returned =>
       obtain ⟨caller,older,stack,_,_,_,_,_,callers⟩ := Frames.returnValues_next _ t values returned
       change c.callers = caller :: older at stack
       rw [callers,stack,List.length_cons]
       omega
     | implicit pending void returned =>
       obtain ⟨caller,older,stack,_,_,_,_,_,callers⟩ := Frames.returnValues_next _ t [] returned
       rw [callers,stack,List.length_cons]
       omega
   · rw [(Statements.preserves_frame transfer next).2.1]
     exact Nat.le_refl _

 theorem caller_length_mono (positive : PositiveFrames p) (path : Steps p n c t)
    (unchanged : t.state.nextCell = c.state.nextCell) : t.callers.length ≤ c.callers.length := by
   induction path with
   | refl => exact Nat.le_refl _
   | cons first tail ih =>
     have lower := step_nextCell_mono first
     have upper := steps_nextCell_mono tail
     exact Nat.le_trans (ih (by omega)) (caller_length_step positive first (by omega))

 theorem no_transfer_balanced (positive : PositiveFrames p)
    (next : step p c = .next t) (unchanged : t.state.nextCell = c.state.nextCell)
    (balanced : t.callers.length = c.callers.length) : ¬ FrameTransfer c := by
   intro transfer
   cases Frames.sourceTransfer p c t transfer next with
   | call dst name args site rest pending prepared =>
     obtain ⟨_,_,_,fn,lookup,allocated,_⟩ := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
     have grows := positive name fn lookup
     change t.state.nextCell = c.state.nextCell+fn.locals.length at allocated
     omega
   | returned es values rest pending evaluated returned =>
     obtain ⟨caller,older,stack,_,_,_,_,_,callers⟩ := Frames.returnValues_next _ t values returned
     change c.callers = caller :: older at stack
     rw [callers,stack,List.length_cons] at balanced
     omega
   | implicit pending void returned =>
     obtain ⟨caller,older,stack,_,_,_,_,_,callers⟩ := Frames.returnValues_next _ t [] returned
     rw [callers,stack,List.length_cons] at balanced
     omega

 theorem balanced_no_transfer (positive : PositiveFrames p) (path : Steps p n c t)
    (unchanged : t.state.nextCell = c.state.nextCell) (balanced : t.callers.length = c.callers.length) :
    NoTransferThrough p n c := by
   induction path with
   | refl => intro k middle bound before; omega
   | @cons c middle n t first tail ih =>
     have lower := step_nextCell_mono first
     have upper := steps_nextCell_mono tail
     have equal : middle.state.nextCell = c.state.nextCell := by omega
     have firstCount := caller_length_step positive first equal
     have tailCount := caller_length_mono positive tail (by omega)
     have count : middle.callers.length = c.callers.length := by omega
     have plain := no_transfer_balanced positive first equal count
     have rest := ih (by omega) (by omega)
     intro k before bound prefix_
     cases k with
     | zero => cases prefix_; exact plain
     | succ k =>
       cases prefix_ with
       | cons other prefix_ =>
         have same := Transition.next.inj (other.symm.trans first)
         subst_vars
         exact rest k before (by omega) prefix_

#print axioms no_transfer_through
end SInline.HomeExtension
