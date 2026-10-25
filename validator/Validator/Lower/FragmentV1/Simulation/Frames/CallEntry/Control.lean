import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Builder

/-!
[inferred] A structural path determines the full pending tail within a
function body. The end-function marker shares the root path, so callers
must also retain the source point when using the function-level projection.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — identify complete saved caller continuations.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1

def controlAt (stmt : Stmt) (tail : List ControlPoint) :
    List Nat → Option (ControlPoint × List ControlPoint)
  | [] => some (.statement stmt, tail)
  | index :: rest =>
    match stmt, index with
    | .seq first second, 0 => controlAt first (.statement second :: tail) rest
    | .seq _ second, 1 => controlAt second tail rest
    | .ite prep condition yes no, 0 => controlAt prep (.branch condition yes no :: tail) rest
    | .ite _ condition yes no, 1 => if rest.isEmpty then some (.branch condition yes no, tail) else none
    | .ite _ _ yes _, 2 => controlAt yes tail rest
    | .ite _ _ _ no, 3 => controlAt no tail rest
    | .while prep condition annotation body, 0 =>
      if rest.isEmpty then some (.loopHead prep condition annotation body, tail) else none
    | .while prep condition annotation body, 1 =>
      controlAt prep (.loopTest prep condition annotation body :: tail) rest
    | .while prep condition annotation body, 2 =>
      if rest.isEmpty then some (.loopTest prep condition annotation body, tail) else none
    | .while prep condition annotation body, 3 =>
      controlAt body (.loopNext prep condition annotation body :: tail) rest
    | .while prep condition annotation body, 4 =>
      if rest.isEmpty then some (.loopNext prep condition annotation body, tail) else none
    | .while _ _ annotation _, 5 =>
      if rest.isEmpty then some (.loopBreak annotation, tail) else none
    | _, _ => none
termination_by structural stmt

theorem structural_lookup (stmt : Stmt) (path : List Nat) (tail : List ControlPoint)
    (node : ControlContext.Node) (member : node ∈ ControlContext.statement path tail stmt) :
    ∃ suffix, node.path = path ++ suffix ∧ controlAt stmt tail suffix = some (node.source, node.tail) := by
  induction stmt generalizing path tail with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with rfl | left | right
    · exact ⟨[], by simp, rfl⟩
    · obtain ⟨suffix, hp, hs⟩ := firstIH _ _ left
      exact ⟨0 :: suffix, by simpa only [List.append_assoc, List.cons_append, List.nil_append] using hp, hs⟩
    · obtain ⟨suffix, hp, hs⟩ := secondIH _ _ right
      exact ⟨1 :: suffix, by simpa only [List.append_assoc, List.cons_append, List.nil_append] using hp, hs⟩
  | ite prep condition yes no prepIH yesIH noIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | ((hprep | rfl) | hyes) | hno
    · exact ⟨[], by simp, rfl⟩
    · obtain ⟨suffix, hp, hs⟩ := prepIH _ _ hprep
      exact ⟨0 :: suffix, by simpa only [List.append_assoc, List.cons_append, List.nil_append] using hp, hs⟩
    · exact ⟨[1], rfl, rfl⟩
    · obtain ⟨suffix, hp, hs⟩ := yesIH _ _ hyes
      exact ⟨2 :: suffix, by simpa only [List.append_assoc, List.cons_append, List.nil_append] using hp, hs⟩
    · obtain ⟨suffix, hp, hs⟩ := noIH _ _ hno
      exact ⟨3 :: suffix, by simpa only [List.append_assoc, List.cons_append, List.nil_append] using hp, hs⟩
  | «while» prep condition annotation body prepIH bodyIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | (((rfl | hprep) | rfl) | hbody) | (rfl | rfl)
    · exact ⟨[], by simp, rfl⟩
    · exact ⟨[0], rfl, rfl⟩
    · obtain ⟨suffix, hp, hs⟩ := prepIH _ _ hprep
      exact ⟨1 :: suffix, by simpa only [List.append_assoc, List.cons_append, List.nil_append] using hp, hs⟩
    · exact ⟨[2], rfl, rfl⟩
    · obtain ⟨suffix, hp, hs⟩ := bodyIH _ _ hbody
      exact ⟨3 :: suffix, by simpa only [List.append_assoc, List.cons_append, List.nil_append] using hp, hs⟩
    · exact ⟨[4], rfl, rfl⟩
    · exact ⟨[5], rfl, rfl⟩
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | call | ret | breakLoop | continueLoop =>
    all_goals
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst node
      exact ⟨[], by simp, rfl⟩

theorem structural_path_unique (stmt : Stmt) (path : List Nat) (tail : List ControlPoint)
    (left right : ControlContext.Node)
    (hl : left ∈ ControlContext.statement path tail stmt)
    (hr : right ∈ ControlContext.statement path tail stmt)
    (samePath : left.path = right.path) : left.source = right.source ∧ left.tail = right.tail := by
  obtain ⟨ls, lp, ll⟩ := structural_lookup stmt path tail left hl
  obtain ⟨rs, rp, rr⟩ := structural_lookup stmt path tail right hr
  have same : ls = rs := List.append_cancel_left (lp.symm.trans (samePath.trans rp))
  rw [same, rr] at ll
  exact Prod.mk.inj (Option.some.inj ll.symm)

theorem call_tail_unique (fn : Function) (left right : ControlContext.Node)
    (hl : left ∈ ControlContext.function fn) (hr : right ∈ ControlContext.function fn)
    (samePath : left.path = right.path) (samePoint : left.source = right.source)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site)
    (call : left.source = .statement (.call destinations callee args site)) : left.tail = right.tail := by
  rcases List.mem_append.mp hl with body | last
  · rcases List.mem_append.mp hr with other | last
    · exact (structural_path_unique fn.body [] [] left right body other samePath).2
    · have eq := List.mem_singleton.mp last
      rw [eq] at samePoint
      rw [call] at samePoint
      cases samePoint
  · have eq := List.mem_singleton.mp last
    rw [eq] at call
    cases call

#print axioms structural_lookup
#print axioms call_tail_unique
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
