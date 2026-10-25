import Validator.Lower.FragmentV1.Execution
import Validator.Lower.FragmentV1.ControlContext

/-!
[inferred] Successful administrative and annotation transitions consume zero
machine steps. The target label equality is a required lowering-shape fact;
the frozen ImagePlacement does not currently establish it.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — successful guards are erased, never assumed.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def AtControl (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) : Prop :=
  ControlContext.Current p image a ir s

theorem stateRel_relabel (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (todo : List Task) (h : StateRel p image a ir s)
    (hc : AtControl p image a {ir with todo := todo} s) :
    StateRel p image a {ir with todo := todo} s := by
  exact {
    entryContract := h.entryContract
    rawEntry := h.rawEntry
    artifactEntry := h.artifactEntry
    placed := h.placed
    extent := h.extent
    snapshot := h.snapshot
    publicMemory := h.publicMemory
    publicInitialized := h.publicInitialized
    current := h.current
    callers := h.callers
    control := hc.head p image a _ s
    completeControl := hc
    suspendedControl := h.suspendedControl
    frameShape := h.frameShape
    cellShape := h.cellShape
    homeStorage := h.homeStorage
    activeDistinct := h.activeDistinct
    savedLinks := h.savedLinks
    savedHost := h.savedHost
    reserved := h.reserved
    constants := h.constants
    frameBase := h.frameBase
    stack := h.stack }

namespace Erased

def Source (s : Stmt) : Prop :=
  match s with
  | .skip | .seq .. | .guard .. | .fact .. | .invariant .. | .checkAccess .. |
      .ite .. | .while .. | .breakLoop | .continueLoop => True
  | _ => False

theorem skip_step (p : Program) (ir : Config) (rest : List Task) :
    step p {ir with todo := .stmt .skip :: rest} = .next {ir with todo := rest} := rfl

theorem seq_step (p : Program) (ir : Config) (rest : List Task) (x y : Stmt) :
    step p {ir with todo := .stmt (.seq x y) :: rest} =
      .next {ir with todo := .stmt x :: .stmt y :: rest} := rfl

theorem ite_step (p : Program) (ir : Config) (rest : List Task)
    (prep : Stmt) (condition : Expr) (yes no : Stmt) :
    step p {ir with todo := .stmt (.ite prep condition yes no) :: rest} =
      .next {ir with todo := .stmt prep :: .branch condition yes no :: rest} := rfl

theorem while_step (p : Program) (ir : Config) (rest : List Task)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) :
    step p {ir with todo := .stmt (.while prep condition ann body) :: rest} =
      .next {ir with todo := .loopHead prep condition ann body none :: rest} := rfl

theorem guard_step (p : Program) (ir : Config) (rest : List Task)
    (condition : Expr) (site : Site) (code : String)
    (h : evalBool ir.frame ir.state condition = .ok true) :
    step p {ir with todo := .stmt (.guard condition site code) :: rest} =
      .next {ir with todo := rest} := by
  simp only [step, perform, performStmt, h]
  rfl

theorem fact_step (p : Program) (ir : Config) (rest : List Task) (fact : Fact)
    (h : evalBool ir.frame ir.state fact.proposition = .ok true) :
    step p {ir with todo := .stmt (.fact fact) :: rest} =
      .next {ir with todo := rest} := by
  simp only [step, perform, performStmt, h]
  rfl

theorem invariant_step (p : Program) (ir : Config) (rest : List Task) (clause : Clause)
    (h : evalBool ir.frame ir.state clause.proposition = .ok true) :
    step p {ir with todo := .stmt (.invariant clause) :: rest} =
      .next {ir with todo := rest} := by
  simp only [step, perform, performStmt, h]
  rfl

theorem break_step (p : Program) (ir : Config) (rest next : List Task)
    (h : loopExit false rest = .ok next) :
    step p {ir with todo := .stmt .breakLoop :: rest} =
      .next {ir with todo := next} := by
  simp only [step, perform, performStmt, h]
  rfl

theorem continue_step (p : Program) (ir : Config) (rest next : List Task)
    (h : loopExit true rest = .ok next) :
    step p {ir with todo := .stmt .continueLoop :: rest} =
      .next {ir with todo := next} := by
  simp only [step, perform, performStmt, h]
  rfl

/-- This lemma exposes exactly the zero-word label obligation, without hiding
it in the static guarantees or granting an execution assumption to callers. -/
theorem zero_step (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (todo : List Task)
    (h : StateRel p image a ir s) (hc : AtControl p image a {ir with todo := todo} s) :
    ∃ t, FragmentV1Machine.run 0 s = some t ∧
      StateRel p image a {ir with todo := todo} t :=
  ⟨s, rfl, stateRel_relabel p image a ir s todo h hc⟩

#print axioms guard_step
#print axioms zero_step
end Erased
end Validator.Lower.FragmentV1
