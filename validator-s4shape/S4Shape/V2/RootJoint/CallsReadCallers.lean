import S4Shape.V2.RootJoint.CallsReadTransport
import S4Shape.V2.Prep.OuterSteps

-- @ref LLP 0002.003#118-s4-the-route — restore an actual caller after a checked helper path that performs no frame transfer.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def withCallers (saved : List Caller) (c : Config) : Config := {c with callers := saved}

theorem statement_callers
    (plain : ¬ FrameTransfer {c with todo := .stmt statement :: c.todo})
    (actual : performStmt p c statement = .ok (.next t)) :
    performStmt p (withCallers saved c) statement = .ok (.next (withCallers saved t)) := by
  cases statement with
  | call dst name args site => exact False.elim (plain trivial)
  | ret es => exact False.elim (plain trivial)
  | _ =>
    all_goals simp only [performStmt,withCallers,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
    all_goals repeat' (split at actual <;> (try simp_all [withCallers,Bind.bind,Except.bind,Pure.pure,Except.pure]))
    all_goals cases actual
    all_goals simp_all [withCallers,Functor.map,Except.map]

theorem perform_callers (plain : ¬ FrameTransfer c) (actual : perform p c = .ok (.next t)) :
    perform p (withCallers saved c) = .ok (.next (withCallers saved t)) := by
  cases todo : c.todo with
  | nil => exact False.elim (plain (by simp [FrameTransfer,todo]))
  | cons task rest =>
    cases task with
    | stmt statement =>
      have executed : performStmt p {c with todo := rest} statement = .ok (.next t) := by
        simpa only [perform,todo] using actual
      have simple : ¬ FrameTransfer {{c with todo := rest} with todo := .stmt statement :: rest} := by
        simpa only [Split.restore_todo todo] using plain
      have transported := statement_callers (saved := saved) simple executed
      simpa only [perform,withCallers,todo] using transported
    | _ =>
      all_goals simp only [perform,withCallers,todo,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
      all_goals repeat' (split at actual <;> (try simp_all [withCallers,Bind.bind,Except.bind,Pure.pure,Except.pure]))
      all_goals cases actual
      all_goals simp_all [withCallers,Functor.map,Except.map]

theorem step_callers (plain : ¬ FrameTransfer c) (next : step p c = .next t) :
    step p (withCallers saved c) = .next (withCallers saved t) := by
  have transported := perform_callers (saved := saved) plain (perform_of_next next)
  simp only [step,transported]

theorem no_transfer_tail (first : step p c = .next middle) (plain : NoTransferThrough p (n+1) c) :
    NoTransferThrough p n middle := by
  intro k t bound prefix_
  exact plain (k+1) t (by omega) (.cons first prefix_)

theorem steps_callers (path : Steps p n c t) (plain : NoTransferThrough p n c) :
    Steps p n (withCallers saved c) (withCallers saved t) := by
  induction path with
  | refl => exact .refl _
  | cons first rest ih =>
    exact .cons (step_callers (plain 0 _ (by omega) (.refl _)) first) (ih (no_transfer_tail first plain))

theorem safe_callers (path : Steps p n c t) (plain : NoTransferThrough p n c)
    (safe : AccessSafe p a n c) : AccessSafe p a n (withCallers saved c) := by
  induction path with
  | refl => trivial
  | cons first rest ih =>
    have transported := step_callers (saved := saved) (plain 0 _ (by omega) (.refl _)) first
    simp only [AccessSafe,first] at safe
    simp only [AccessSafe,transported]
    exact ⟨safe.1,ih (no_transfer_tail first plain) safe.2⟩

theorem segment_callers (run : Segment p statement c .returned values t n)
    (plain : NoTransferThrough p n {c with todo := .stmt statement :: c.todo}) :
    Segment p statement (withCallers saved c) .returned values (withCallers saved t) n := by
  cases run with
  | returned path pending scope evaluated =>
    exact .returned (steps_callers path plain) pending rfl evaluated

theorem ready_callers (ready : FrameReady fn c)
    (ranks : ∀ caller ∈ saved, callRank fn.name < callRank caller.frame.function) :
    FrameReady fn (withCallers saved c) := by
  rcases ready with ⟨name,results,shape,distinct,bounds,roots,params,temps,fresh,_⟩
  exact ⟨name,results,shape,distinct,bounds,roots,params,temps,fresh,ranks⟩

theorem effect_callers (effect : Effect fn c t allowed mutable) :
    Effect fn (withCallers saved c) (withCallers saved t) allowed mutable := by
  rcases effect with ⟨frame,_,grows,fresh,bytes,init,cells,params,trace⟩
  exact ⟨frame,rfl,grows,fresh,bytes,init,cells,params,trace⟩

#print axioms steps_callers
#print axioms segment_callers
#print axioms safe_callers
end S4Shape.V2.RootJoint.CallsReadTransport
