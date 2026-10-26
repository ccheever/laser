import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.Build
import S4Homes.Recipe.CallRows.ReturnResume.Resolve
import S4Homes.Recipe.CallRows.ReturnResume.Nodes

/-!
[observed] Port of S3 return-resumption control proof over configured executable syntax.
-- @ref LLP 0002.003#118-s4-the-route — retain exact continuation routes after widening homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Encode (Item Label)
open Simulation.Frames (lookup_function registerCode)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
structure SyntaxImage (p : Program) (image : Image) where
  symbolic : BuildState
  labels : Labels
  all : Labels
  bytes : Nat
  lowered : S4Homes.recipeProgram atomicWide p image.allocation = .ok symbolic
  gathered : gatherLabels symbolic.items 0 {} = .ok (labels, bytes)
  resolved : resolveItems labels all symbolic.items 0 = .ok image.intentions
  nodes : symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes
  calls : symbolic.calls.mapM (resolveCall labels) = .ok image.calls

theorem syntaxImage_exists (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) : Nonempty (SyntaxImage p image) := by
  obtain ⟨symbolic, labels, bytes, all, lowered, gathered, resolved, nodes, calls⟩ :=
    Validator.Lower.FragmentV1.S4Homes.Recipe.static_resolution static
  exact ⟨⟨symbolic, labels, all, bytes, lowered, gathered, resolved, nodes, calls⟩⟩

structure FlowSlice {p : Program} {image : Image} (spec : SyntaxImage p image) (action : Build α) where
  fresh : Nat
  result : α
  output : BuildState
  before : List Item
  after : List Item
  run : action.run {fresh} = .ok (result, output)
  items : spec.symbolic.items = before ++ output.items.reverse ++ after
  nodes : ∀ node ∈ output.nodes, node ∈ spec.symbolic.nodes
  calls : ∀ site ∈ output.calls, site ∈ spec.symbolic.calls

def FlowSlice.start {p : Program} {image : Image} {spec : SyntaxImage p image} {action : Build α}
    (slice : FlowSlice spec action) : Nat := itemBytes slice.before

def FlowSlice.finish {p : Program} {image : Image} {spec : SyntaxImage p image} {action : Build α}
    (slice : FlowSlice spec action) : Nat := slice.start + itemBytes slice.output.items.reverse

def FlowSlice.castAction {p : Program} {image : Image} {spec : SyntaxImage p image}
    {action other : Build α} (slice : FlowSlice spec action) (same : action = other) : FlowSlice spec other := {
  fresh := slice.fresh, result := slice.result, output := slice.output, before := slice.before, after := slice.after,
  run := same ▸ slice.run, items := slice.items, nodes := slice.nodes, calls := slice.calls }

theorem FlowSlice.split {p : Program} {image : Image} {spec : SyntaxImage p image}
    {action : Build α} {next : α → Build β} (tail : ∀ value, Tail (next value))
    (slice : FlowSlice spec (action >>= next)) :
    ∃ (left : FlowSlice spec action) (right : FlowSlice spec (next left.result)),
      left.start = slice.start ∧ left.finish = right.start ∧ right.finish = slice.finish := by
  obtain ⟨value, middle, first, last⟩ := run_bind_ok slice.run
  obtain ⟨suffix, suffixRun, outputEq⟩ := isolate (tail value) last
  let left : FlowSlice spec action := {
    fresh := slice.fresh, result := value, output := middle,
    before := slice.before, after := suffix.items.reverse ++ slice.after,
    run := first,
    items := by rw [slice.items, outputEq]; simp only [appendTail, List.reverse_append, List.append_assoc],
    nodes := fun node member => slice.nodes node (by rw [outputEq]; exact List.mem_append_right _ member),
    calls := fun site member => slice.calls site (by rw [outputEq]; exact List.mem_append_right _ member) }
  let right : FlowSlice spec (next left.result) := {
    fresh := middle.fresh, result := slice.result, output := suffix,
    before := slice.before ++ middle.items.reverse, after := slice.after,
    run := suffixRun,
    items := by rw [slice.items, outputEq]; simp only [appendTail, List.reverse_append, List.append_assoc],
    nodes := fun node member => slice.nodes node (by rw [outputEq]; exact List.mem_append_left _ member),
    calls := fun site member => slice.calls site (by rw [outputEq]; exact List.mem_append_left _ member) }
  refine ⟨left, right, rfl, ?_, ?_⟩
  · simp only [FlowSlice.finish, FlowSlice.start, left, right, resume_itemBytes_append]
  · simp only [FlowSlice.finish, FlowSlice.start, left, right, resume_itemBytes_append, outputEq,
      appendTail, List.reverse_append, Nat.add_assoc]

theorem FlowSlice.freshBind {p : Program} {image : Image} {spec : SyntaxImage p image}
    {next : Label → Build α} (slice : FlowSlice spec (freshLabel >>= next)) :
    ∃ (label : Label) (child : FlowSlice spec (next label)),
      child.start = slice.start ∧ child.finish = slice.finish := by
  let label := "L" ++ toString slice.fresh
  let child : FlowSlice spec (next label) := {
    fresh := slice.fresh + 1, result := slice.result, output := slice.output,
    before := slice.before, after := slice.after,
    run := slice.run, items := slice.items, nodes := slice.nodes, calls := slice.calls }
  exact ⟨label, child, rfl, rfl⟩

theorem FlowSlice.mark {p : Program} {image : Image} {spec : SyntaxImage p image}
    (label : Label) (slice : FlowSlice spec (FragmentV1Alloc.mark label)) :
    spec.labels[label]? = some slice.start ∧ slice.finish = slice.start := by
  have outputEq : slice.output = {items := [.label label], fresh := slice.fresh} := by
    exact (congrArg Prod.snd (Except.ok.inj slice.run)).symm
  have items : spec.symbolic.items = slice.before ++ .label label :: slice.after := by
    simpa only [outputEq, List.reverse_cons, List.reverse_nil, List.nil_append, List.append_assoc, List.singleton_append] using slice.items
  refine ⟨gatherLabels_mark slice.before slice.after label spec.labels spec.bytes (by rw [← items]; exact spec.gathered), ?_⟩
  simp only [FlowSlice.finish, outputEq, List.reverse_cons, List.reverse_nil, List.nil_append, itemBytes, Nat.add_zero]

theorem FlowSlice.addNode {p : Program} {image : Image} {spec : SyntaxImage p image}
    (ctx : Context) (path : List Nat) (source : ControlPoint) (start finish : Label) (exits : Exits)
    (slice : FlowSlice spec (addNode ctx path source start finish exits)) :
    (⟨ctx.fn.name, path, source, start, finish, exits.returned, exits.broken, exits.continued⟩ : SymbolicNode) ∈
      spec.symbolic.nodes ∧ slice.finish = slice.start := by
  have outputEq : slice.output = {nodes := [⟨ctx.fn.name, path, source, start, finish,
      exits.returned, exits.broken, exits.continued⟩], fresh := slice.fresh} :=
    (congrArg Prod.snd (Except.ok.inj slice.run)).symm
  refine ⟨slice.nodes _ (by rw [outputEq]; exact List.mem_singleton_self _), ?_⟩
  simp only [FlowSlice.finish, outputEq, List.reverse_nil, itemBytes, Nat.add_zero]

#print axioms FlowSlice.split

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
