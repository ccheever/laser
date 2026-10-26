import S4Shape.Callee.LiteWireCallSyntax
import S4Shape.V2.RootJoint.Calls

-- @ref LLP 0002.003#118-s4-the-route — isolate no-call helper execution from the storage of the suspended root.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
open S4Shape.Callee.LiteWire
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure Tracked (fn : Function) (base c : Config) : Prop where
  frame : c.frame = base.frame
  callers : c.callers = []
  source : SourceTracked fn base c
  calls : CallsTracked fn base c

theorem Tracked.initial (scope : base.callers = [])
    (scopeChecked : stmtScoped false fn.body = true) (returns : tailReturn fn.body = true) :
    Tracked fn base {base with todo := .stmt fn.body :: base.todo} := by
  refine ⟨rfl,scope,⟨?_,?_⟩,⟨?_,?_⟩⟩
  · intro _
    exact ⟨[.stmt fn.body],rfl,sourceActive_initial scopeChecked returns⟩
  · intro caller member
    rw [scope] at member
    cases member
  · intro _
    refine ⟨[.stmt fn.body],rfl,?_⟩
    intro task member name used
    have eq := List.mem_singleton.mp member
    subst task
    exact used
  · intro caller member
    rw [scope] at member
    cases member

theorem Tracked.no_call (tracked : Tracked fn base c) (empty : base.todo = [])
    (noCalls : Showcase.FragmentV1.calls fn.body = []) : ¬ CallHead c := by
  obtain ⟨active,todo,origin⟩ := tracked.calls.current tracked.frame
  have activeEq : active = c.todo := by simpa only [empty,List.append_nil] using todo.symm
  intro ⟨dst,name,args,site,rest,pending⟩
  have impossible := origin (.stmt (.call dst name args site)) (by rw [activeEq,pending]; simp)
    name (by simp [taskCalls,Showcase.FragmentV1.calls])
  rw [noCalls] at impossible
  cases impossible

theorem Tracked.no_transfer (tracked : Tracked fn base c) (empty : base.todo = [])
    (noCalls : Showcase.FragmentV1.calls fn.body = []) (next : step p c = .next t) : ¬ FrameTransfer c := by
  intro transfer
  cases Frames.sourceTransfer p c t transfer next with
  | call dst name args site rest pending prepared =>
    exact tracked.no_call empty noCalls ⟨dst,name,args,site,rest,pending⟩
  | returned es values rest pending evaluated returned =>
    obtain ⟨caller,older,scope,_⟩ := Frames.returnValues_next _ t values returned
    simp only [tracked.callers] at scope
    cases scope
  | implicit pending void returned =>
    obtain ⟨caller,older,scope,_⟩ := Frames.returnValues_next c t [] returned
    rw [tracked.callers] at scope
    cases scope

theorem Tracked.next (tracked : Tracked fn base c) (empty : base.todo = [])
    (noCalls : Showcase.FragmentV1.calls fn.body = []) (cert : ordinarySyntaxSupported fn mutable = true)
    (old : OldActivation p base.frame base.state.nextCell) (bound : base.state.nextCell ≤ c.state.nextCell)
    (next : step p c = .next t) : Tracked fn base t := by
  have plain := tracked.no_transfer empty noCalls next
  have metadata := Statements.preserves_frame plain next
  exact ⟨metadata.1.trans tracked.frame,metadata.2.1.trans tracked.callers,
    tracked.source.next cert old bound next,tracked.calls.next tracked.source cert old bound next⟩

def NoTransferThrough (p : Program) (n : Nat) (c : Config) : Prop :=
  ∀ k middle, k < n → Steps p k c middle → ¬ FrameTransfer middle

theorem no_transfer_through (tracked : Tracked fn base c) (empty : base.todo = [])
    (noCalls : Showcase.FragmentV1.calls fn.body = []) (cert : ordinarySyntaxSupported fn mutable = true)
    (old : OldActivation p base.frame base.state.nextCell) (bound : base.state.nextCell ≤ c.state.nextCell)
    (path : Steps p n c t) : NoTransferThrough p n c := by
  induction path with
  | refl => intro k middle small prefix_; omega
  | @cons c next n t first rest ih =>
    have nextTracked := tracked.next empty noCalls cert old bound first
    have later := ih nextTracked (Nat.le_trans bound (step_nextCell_mono first))
    intro k middle small prefix_
    cases k with
    | zero => cases prefix_; exact tracked.no_transfer empty noCalls first
    | succ k =>
      cases prefix_ with
      | cons first' prefix_ =>
        have eq := Transition.next.inj (first'.symm.trans first)
        subst_vars
        exact later k middle (by omega) prefix_

#print axioms no_transfer_through
end S4Shape.V2.RootJoint.CallsReadTransport
