import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.FunctionKeys

/-!
[inferred] Resolve structural call keys without losing their uniqueness.
-- @ref LLP 0002.003#34-producers — the saved caller/path pair selects one image return byte.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

def boundaryKey (site : CallBoundary) : Name × List Nat := (site.caller, site.path)

theorem resolved_call_key (labels : Labels) (site : SymbolicCall) (boundary : CallBoundary)
    (run : resolveCall labels site = .ok boundary) : boundaryKey boundary = callKey site := by
  cases offset : labelOffset labels site.returnLabel with
  | error e => simp [resolveCall, offset, bind, Except.bind] at run
  | ok byte =>
    have same : boundary = ⟨site.caller, site.callee, site.path, byte, site.continuation⟩ := by
      simpa [resolveCall, offset, bind, Except.bind, pure, Except.pure] using run.symm
    rw [same]
    rfl

theorem resolved_call_keys (labels : Labels) (sites : List SymbolicCall) (boundaries : List CallBoundary)
    (run : sites.mapM (resolveCall labels) = .ok boundaries) :
    boundaries.map boundaryKey = sites.map callKey := by
  induction sites generalizing boundaries with
  | nil => cases run; rfl
  | cons site sites ih =>
    cases first : resolveCall labels site with
    | error e => simp [List.mapM_cons, first, bind, Except.bind] at run
    | ok boundary =>
      cases last : sites.mapM (resolveCall labels) with
      | error e => simp [List.mapM_cons, first, last, bind, Except.bind] at run
      | ok rest =>
        have same : boundaries = boundary :: rest := by
          simpa [List.mapM_cons, first, last, bind, Except.bind, pure, Except.pure] using run.symm
        simp only [same, List.map_cons, resolved_call_key labels site boundary first, ih rest last]

theorem lowerProgram_keys_nodup (p : Program) (allocation : AllocationCandidate) (symbolic : BuildState)
    (valid : p.validate = .ok ()) (run : lowerProgram p allocation = .ok symbolic) :
    (symbolic.calls.map callKey).Nodup := by
  cases lookup : p.function p.entry.function with
  | error e => simp [lowerProgram, fromIR, lookup, Except.mapError, bind, Except.bind] at run
  | ok root =>
    have lowered : lowerFunctions p allocation
        (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0 = .ok symbolic := by
      simpa only [lowerProgram, fromIR, lookup, Except.mapError, bind, Except.bind] using run
    rw [lowerFunctions_keys p allocation _ 0 symbolic lowered]
    apply functionKeys_nodup
    have names := valid_function_names p valid
    have rootName := (lookup_function lookup).2
    apply List.nodup_cons.mpr
    refine ⟨?_, ?_⟩
    · intro headMember
      obtain ⟨fn, member, same⟩ := List.mem_map.mp headMember
      have different := (List.mem_filter.mp member).2
      simp only [same, rootName, bne_self_eq_false, Bool.false_eq_true] at different
    · exact names.sublist (List.filter_sublist.map _)

theorem image_call_keys_nodup (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) : (image.calls.map boundaryKey).Nodup := by
  obtain ⟨symbolic, labels, _, _, lowered, _, _, _, _, calls⟩ := static_resolution p candidate image static
  rw [resolved_call_keys labels symbolic.calls image.calls calls]
  exact lowerProgram_keys_nodup p candidate symbolic static.valid lowered

theorem call_boundary_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (left right : CallBoundary)
    (hl : left ∈ image.calls) (hr : right ∈ image.calls)
    (caller : left.caller = right.caller) (path : left.path = right.path) : left = right := by
  exact key_injective boundaryKey image.calls (image_call_keys_nodup p candidate image static)
    left right hl hr (Prod.ext caller path)

#print axioms call_boundary_unique
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
