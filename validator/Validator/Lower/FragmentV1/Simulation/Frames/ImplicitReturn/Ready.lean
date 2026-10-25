import Validator.Lower.FragmentV1.Simulation.Frames.Split
import Validator.Lower.FragmentV1.Simulation.Frames.Context

/-!
[inferred] Proved source, arity and assembly parts of implicit-return preparation.
The remaining work is to align the certified end node with its egress slice.
-- @ref LLP 0002.003#34-producers — reduce void preparation to the exact syntactic egress location.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem void_result_slots (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (void : ir.frame.results = []) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = ir.frame.function) :
    ResultSlots a layout [] s := by
  obtain ⟨fn, lookup, _, results, _⟩ := related.frameShape.1
  obtain ⟨fnMember, fnName⟩ := lookup_function lookup
  have matching := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1
    fn fnMember (fnName.trans function.symm)
  have empty : layout.results.length = 0 := by
    rw [matching.2.2.2.1, ← results, void]
    rfl
  exact ⟨empty, by simp⟩

theorem statement_node_not_end (stmt : Stmt) (path : List Nat) (tail : List ControlPoint)
    (node : ControlContext.Node) (member : node ∈ ControlContext.statement path tail stmt) :
    node.source ≠ .endFunction := by
  induction stmt generalizing path tail with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, or_assoc] at member
    rcases member with rfl | first | second
    · simp
    · exact firstIH _ _ first
    · exact secondIH _ _ second
  | ite prep condition yes no prepIH yesIH noIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with rfl | prep | rfl | yes | no
    · simp
    · exact prepIH _ _ prep
    · simp
    · exact yesIH _ _ yes
    · exact noIH _ _ no
  | «while» prep condition annotation body prepIH bodyIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with rfl | rfl | prep | rfl | body | rfl | rfl
    · simp
    · simp
    · exact prepIH _ _ prep
    · simp
    · exact bodyIH _ _ body
    · simp
    · simp
  | _ =>
    simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
    subst node
    simp

theorem empty_current_end (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (todo : ir.todo = []) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧ node.path = [] ∧
      node.source = .endFunction ∧
      s.machine.pc = a.imageBase + BitVec.ofNat 64 node.code.startByte := by
  obtain ⟨fn, _, source, member, node, nodeMember, function, path, point, tasksMatch, pc⟩ :=
    related.completeControl
  have endSource : source.source = .endFunction := by
    cases h : source.source <;> simp_all [ControlContext.Node.matches]
  have sourceEq : source = ⟨[], .endFunction, []⟩ := by
    rcases List.mem_append.mp member with statement | endNode
    · exact False.elim (statement_node_not_end fn.body [] [] source statement endSource)
    · exact List.mem_singleton.mp endNode
  exact ⟨node, nodeMember, function, path.trans (congrArg ControlContext.Node.path sourceEq),
    point.trans endSource, pc⟩

theorem implicit_return_of_slice (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (void : ir.frame.results = []) (returned : returnValues ir [] = .ok (.next next))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ nestedReturn layout ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    ∃ t, Word.Segment image s t ∧ ReturnReady p image a ir next t := by
  exact ⟨s, Word.Segment.refl image s, [], layout, before, after,
    dataRel_of_stateRel p image a ir s related, returned, member, function,
    void_result_slots p candidate image static a ir s related void layout member function,
    instructions, pc⟩

#print axioms void_result_slots
#print axioms statement_node_not_end
#print axioms empty_current_end
#print axioms implicit_return_of_slice

end Validator.Lower.FragmentV1.Simulation.Frames
