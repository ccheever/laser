import S4Homes.Recipe.QRet.ImplicitLocation
import Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Ready

/-!
[observed] S3's zero-word implicit-return argument uses result arity, complete
control and saved-link ownership only. The configured location proof supplies
the actual S4 egress; no backing for undefined homes is needed.
-- @ref LLP 0002.003#118-s4-the-route — reuse void-return preparation with configured end labels.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem nested_not_entry (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (caller : Caller) (rest : List Caller) (callers : ir.callers = caller :: rest) :
    ir.frame.function ≠ p.entry.function := by
  have links := related.savedLinks
  rw [callers] at links
  have entry := Simulation.Frames.savedLinks_entry p image a s
    ((caller :: rest).map (·.frame)) rest links.2
  have member : p.entry.function ∈ ir.callers.map (·.frame.function) := by
    simpa only [callers, List.map_map, Function.comp_def] using entry
  exact (List.pairwise_cons.mp related.activeDistinct).1 _ member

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
    rcases List.mem_append.mp member with recipeStatement | endNode
    · exact False.elim (Simulation.Frames.statement_node_not_end fn.body [] [] source recipeStatement endSource)
    · exact List.mem_singleton.mp endNode
  exact ⟨node, nodeMember, function, path.trans (congrArg ControlContext.Node.path sourceEq),
    point.trans endSource, pc⟩

theorem void_result_slots (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (void : ir.frame.results = []) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (function : layout.function = ir.frame.function) :
    ResultSlots a layout [] s := by
  obtain ⟨fn, lookup, _, results, _⟩ := related.frameShape.1
  obtain ⟨fnMember, fnName⟩ := Simulation.Frames.lookup_function lookup
  have matching := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1
    fn fnMember (fnName.trans function.symm)
  have empty : layout.results.length = 0 := by
    rw [matching.2.2.2.1, ← results, void]
    rfl
  exact ⟨empty, by simp⟩

theorem implicit_return (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (_homes : HomeLaws) :
    ImplicitReturnCorrect p image := by
  intro a ir next s related todo void returned _safe
  obtain ⟨caller, rest, callers, _⟩ := Simulation.Frames.returnValues_void ir next returned
  have nonentry := nested_not_entry p image a ir s related caller rest callers
  obtain ⟨node, nodeMember, nodeFunction, _nodePath, nodeSource, nodePC⟩ :=
    empty_current_end p image a ir s related todo
  obtain ⟨fn, lookup, _⟩ := related.frameShape.1
  have name := (Simulation.Frames.lookup_function lookup).2
  obtain ⟨layout, member, function, before, after, instructions, offset⟩ :=
    static_end_egress p candidate image h fn
      (by simpa only [name] using lookup) (by simpa only [name] using nonentry)
      node nodeMember (nodeFunction.trans name.symm) nodeSource
  have pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length) := by
    rw [nodePC, offset]
  exact ⟨s, Word.Segment.refl image s, [], layout, before, after,
    dataRel_of_stateRel related, returned, member, function.trans name,
    void_result_slots p candidate image h a ir s related void layout member (function.trans name),
    instructions, pc⟩

#print axioms implicit_return
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
