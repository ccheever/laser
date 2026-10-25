import Validator.Lower.FragmentV1.Simulation.Frames.Source
import Validator.Lower.FragmentV1.DAGValidation

/-!
[inferred] Complete control contexts recover actual structural call edges,
including suspended callers. The no-call case of FrameSteps then has no
successful frame transfer; root returns belong to terminal completion.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — use structural call edges rather than a callee summary.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem function_lookup (p : Program) (name : Name) (fn : Function)
    (h : p.function name = .ok fn) : fn ∈ p.functions ∧ fn.name = name := by
  unfold Program.function at h
  cases found : p.functions.find? (·.name == name) with
  | none => simp [found, Option.toExcept] at h
  | some actual =>
    have same : actual = fn := by simpa [found, Option.toExcept] using h
    subst actual
    exact ⟨List.mem_of_find?_eq_some found, by simpa using List.find?_some found⟩

theorem structural_call (statement : Stmt) (path : List Nat) (tail : List ControlPoint)
    (node : ControlContext.Node) (member : node ∈ ControlContext.statement path tail statement)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site)
    (call : node.source = .statement (.call destinations callee args site)) :
    callee ∈ calls statement := by
  induction statement generalizing path tail with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with rfl | hfirst | hsecond
    · cases call
    · exact List.mem_append_left _ (firstIH _ _ hfirst)
    · exact List.mem_append_right _ (secondIH _ _ hsecond)
  | ite prep condition yes no prepIH yesIH noIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | ((hprep | rfl) | hyes) | hno
    · cases call
    · exact List.mem_append_left _ (List.mem_append_left _ (prepIH _ _ hprep))
    · cases call
    · exact List.mem_append_left _ (List.mem_append_right _ (yesIH _ _ hyes))
    · exact List.mem_append_right _ (noIH _ _ hno)
  | «while» prep condition annotation body prepIH bodyIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | (((rfl | hprep) | rfl) | hbody) | (rfl | rfl)
    · cases call
    · cases call
    · exact List.mem_append_left _ (prepIH _ _ hprep)
    · cases call
    · exact List.mem_append_right _ (bodyIH _ _ hbody)
    · cases call
    · cases call
  | call dst name actuals location =>
    have same : node = ⟨path, .statement (.call dst name actuals location), tail⟩ := by
      simpa only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] using member
    rw [same] at call
    cases call
    exact List.mem_singleton_self _
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | ret | breakLoop | continueLoop =>
    all_goals
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst node
      cases call

theorem function_call (fn : Function) (node : ControlContext.Node)
    (member : node ∈ ControlContext.function fn) (destinations : List Name)
    (callee : Name) (args : List CallArg) (site : Site)
    (call : node.source = .statement (.call destinations callee args site)) :
    callee ∈ calls fn.body := by
  rcases List.mem_append.mp member with body | finish
  · exact structural_call fn.body [] [] node body destinations callee args site call
  · have same : node = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finish
    rw [same] at call
    cases call

theorem current_call_edge (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : StateRel p image a ir s)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site)
    (tail : List Task) (todo : ir.todo = .stmt (.call destinations callee args site) :: tail) :
    ∃ fn, p.function ir.frame.function = .ok fn ∧ callee ∈ calls fn.body := by
  obtain ⟨fn, lookup, source, member, _, _, _, _, _, matched, _⟩ := h.completeControl
  have head := source.head_matches ir.todo matched
  rw [todo] at head
  have call : source.source = .statement (.call destinations callee args site) := by
    cases hs : source.source <;> simp [hs, ControlPoint.matches] at head
    exact congrArg ControlPoint.statement head
  exact ⟨fn, lookup, function_call fn source member destinations callee args site call⟩

theorem suspended_call_edge (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : StateRel p image a ir s)
    (caller : Caller) (rest : List Caller) (hc : ir.callers = caller :: rest) :
    ∃ fn, p.function caller.frame.function = .ok fn ∧ ir.frame.function ∈ calls fn.body := by
  have suspended := h.suspendedControl
  rw [hc] at suspended
  obtain ⟨fn, lookup, source, member, destinations, args, location, call, _⟩ := suspended
  exact ⟨fn, lookup, function_call fn source member destinations ir.frame.function args location call⟩

def NoCalls (p : Program) : Prop := ∀ fn ∈ p.functions, calls fn.body = []

theorem frame_steps_noCalls (p : Program) (image : Image) (noCalls : NoCalls p) : FrameSteps p image := by
  intro a ir next s h transfer stepped _safe
  have root : ir.callers = [] := by
    cases callers : ir.callers with
    | nil => rfl
    | cons caller rest =>
      obtain ⟨fn, lookup, edge⟩ := suspended_call_edge p image a ir s h caller rest callers
      rw [noCalls fn (function_lookup p caller.frame.function fn lookup).1] at edge
      cases edge
  cases sourceTransfer p ir next transfer stepped with
  | call dst name args site rest todo prepared =>
    obtain ⟨fn, lookup, edge⟩ := current_call_edge p image a ir s h dst name args site rest todo
    rw [noCalls fn (function_lookup p ir.frame.function fn lookup).1] at edge
    cases edge
  | returned expressions values rest todo evaluated returned =>
    exact False.elim (root_return_not_next {ir with todo := rest} values next root returned)
  | implicit todo void returned =>
    exact False.elim (root_return_not_next ir [] next root returned)

#print axioms structural_call
#print axioms frame_steps_noCalls

end Validator.Lower.FragmentV1.Simulation.Frames
