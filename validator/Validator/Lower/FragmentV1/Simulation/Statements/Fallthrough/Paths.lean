import Validator.Lower.FragmentV1.Simulation.Statements.BranchResolution
import Validator.Lower.FragmentV1.Simulation.Statements.StatementShape
import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees

/-!
[inferred] Finite paths contain only resolved non-linking branches. Source
continuations retain the whole pending stack; byte positions come from the
actual globally embedded builder output.
-- @ref LLP 0002.003#34-producers — execute certified join branches at their actual image positions.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

inductive Path (image : Image) : Nat → Nat → Prop where
  | refl (offset : Nat) : Path image offset offset
  | branch (index destination : Nat)
      (member : image.intentions[index]? = some
        (.branch false (BitVec.ofInt 64 ((destination : Int) - (4*index : Nat))))) :
      Path image (4*index) destination
  | trans {first middle last : Nat} :
      Path image first middle → Path image middle last → Path image first last

theorem Path.execute {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {s : FragmentV1Machine.State} {first last : Nat} (path : Path image first last)
    (related : DataRel p image a ir s)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 first) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 last := by
  induction path generalizing s with
  | refl => exact ⟨s, Word.Segment.refl image s, related, pc⟩
  | branch index destination member =>
    obtain ⟨segment, data⟩ := control_instruction related (.branch _) index member pc
    refine ⟨_, segment, data, ?_⟩
    rw [pcOnly_exec (.branch _)]
    change s.machine.pc + BitVec.ofInt 64 ((destination : Int) - (4*index : Nat)) = _
    rw [pc]
    exact relative_target _ _ _
  | trans first second ihFirst ihSecond =>
    obtain ⟨middle, segment, data, pc⟩ := ihFirst related pc
    obtain ⟨last, suffix, data, pc⟩ := ihSecond data pc
    exact ⟨last, segment.trans suffix, data, pc⟩

def position (before : List Item) (state : BuildState) : Nat :=
  itemBytes (before ++ state.items.reverse)

def Embedded {image : Image} (stream : Stream image) (before : List Item)
    (output : BuildState) : Prop :=
  (∃ after, stream.symbolic.items = before ++ output.items.reverse ++ after) ∧
    ∀ node ∈ output.nodes, node ∈ stream.symbolic.nodes

theorem embedded_before {image : Image} {stream : Stream image} {before : List Item}
    {action : Build α} (tail : Tail action) {input output : BuildState} {value : α}
    (run : action.run input = .ok (value, output)) (embedded : Embedded stream before output) :
    Embedded stream before input := by
  obtain ⟨isolated, _, eq⟩ := isolate tail run
  obtain ⟨⟨after, items⟩, nodes⟩ := embedded
  constructor
  · refine ⟨isolated.items.reverse ++ after, ?_⟩
    simp only [eq, appendTail, List.reverse_append, List.append_assoc] at items
    simpa only [List.append_assoc] using items
  · intro node member
    apply nodes
    simp [eq, appendTail, member]

theorem embedded_mark {image : Image} {stream : Stream image} {before : List Item}
    {input output : BuildState} {label : Label}
    (run : (mark label).run input = .ok ((), output))
    (embedded : Embedded stream before output) :
    stream.labels.get? label = some (position before input) := by
  have eq : output = {input with items := .label label :: input.items} :=
    (congrArg Prod.snd (Except.ok.inj run)).symm
  obtain ⟨⟨after, items⟩, _⟩ := embedded
  have gathered := stream.gathered
  have shape : stream.symbolic.items = (before ++ input.items.reverse) ++ .label label :: after := by
    simpa only [eq, List.reverse_cons, List.append_assoc, List.singleton_append] using items
  rw [shape] at gathered
  simpa only [position, Nat.zero_add, Std.TreeMap.Raw.get?_eq_getElem?] using
    gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered

theorem embedded_branch {image : Image} {stream : Stream image} {before : List Item}
    {input output : BuildState} {label : Label} {destination : Nat}
    (run : (emit (.branch false label)).run input = .ok ((), output))
    (embedded : Embedded stream before output)
    (target : stream.labels.get? label = some destination) :
    Path image (position before input) destination := by
  have eq : output = {input with items := .branch false label :: input.items} :=
    (congrArg Prod.snd (Except.ok.inj run)).symm
  obtain ⟨⟨after, items⟩, _⟩ := embedded
  have shape : stream.symbolic.items = (before ++ input.items.reverse) ++ .branch false label :: after := by
    simpa only [eq, List.reverse_cons, List.append_assoc, List.singleton_append] using items
  obtain ⟨index, offset, member⟩ := branch_at stream _ after label destination shape target
  change Path image (itemBytes (before ++ input.items.reverse)) destination
  rw [offset]
  exact .branch index destination (by simpa only [offset] using member)

theorem position_mark {before : List Item} {input output : BuildState} {label : Label}
    (run : (mark label).run input = .ok ((), output)) :
    position before output = position before input := by
  have eq : output = {input with items := .label label :: input.items} :=
    (congrArg Prod.snd (Except.ok.inj run)).symm
  simp [eq, position, itemBytes_append, itemBytes]

theorem position_addNode {before : List Item} {input output : BuildState}
    {ctx : Context} {path : List Nat} {point : ControlPoint} {start finish : Label} {exits : Exits}
    (run : (addNode ctx path point start finish exits).run input = .ok ((), output)) :
    position before output = position before input := by
  cases run
  rfl

def Target (image : Image) (fn : Function) (source : ControlContext.Node) (offset : Nat) : Prop :=
  ∃ node ∈ image.nodes, node.function = fn.name ∧ node.path = source.path ∧
    node.source = source.source ∧ node.code.startByte = offset

def stack (node : ControlContext.Node) : List ControlPoint :=
  match node.source with
  | .endFunction => []
  | source => source :: node.tail

theorem stack_matches {source : ControlContext.Node} {rest : List Task}
    (eq : stack source = rest.map ControlContext.point) : source.matches rest := by
  cases hs : source.source with
  | endFunction =>
    have empty : rest.map ControlContext.point = [] := by simpa only [stack, hs] using eq.symm
    simpa only [ControlContext.Node.matches, hs] using List.map_eq_nil_iff.mp empty
  | _ => simpa only [stack, ControlContext.Node.matches, hs] using eq.symm

def Resume (image : Image) (fn : Function) (tail : List ControlPoint) (offset : Nat) : Prop :=
  ∃ destination ∈ ControlContext.function fn, ∃ target,
    Target image fn destination target ∧ stack destination = tail ∧ Path image offset target

theorem resume_target {image : Image} {fn : Function} {source : ControlContext.Node} {offset : Nat}
    (member : source ∈ ControlContext.function fn) (target : Target image fn source offset) :
    Resume image fn (stack source) offset :=
  ⟨source, member, offset, target, rfl, .refl _⟩

theorem resume_path {image : Image} {fn : Function} {tail : List ControlPoint} {first last : Nat}
    (path : Path image first last) (resume : Resume image fn tail last) :
    Resume image fn tail first := by
  obtain ⟨destination, member, target, node, stack, suffix⟩ := resume
  exact ⟨destination, member, target, node, stack, .trans path suffix⟩

theorem target_label {image : Image} {stream : Stream image} {fn : Function}
    {source : ControlContext.Node} {symbolic : SymbolicNode} {offset : Nat}
    (member : symbolic ∈ stream.symbolic.nodes)
    (function : symbolic.function = fn.name) (path : symbolic.path = source.path)
    (point : symbolic.source = source.source)
    (label : stream.labels.get? symbolic.startLabel = some offset) :
    Target image fn source offset := by
  obtain ⟨node, inImage, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes member
  have key := resolveNode_key resolved
  refine ⟨node, inImage, ?_, ?_, ?_, ?_⟩
  · exact (congrArg Prod.fst key).trans function
  · exact (congrArg (fun key : NodeKey => key.2.1) key).trans path
  · exact (congrArg (fun key : NodeKey => key.2.2) key).trans point
  · exact Option.some.inj ((resolveNode_start resolved).symm.trans label)

theorem statement_target {image : Image} {stream : Stream image} {before : List Item}
    {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {statement : Stmt} {input output : BuildState} {tail : List ControlPoint}
    (run : (Certificate.statement ctx path exits continuation statement).run input = .ok ((), output))
    (embedded : Embedded stream before output) :
    Target image ctx.fn ⟨path, .statement statement, tail⟩ (position before input) := by
  obtain ⟨member, rest, shape⟩ := statement_root run
  obtain ⟨after, items⟩ := embedded.1
  have gathered := stream.gathered
  have shape : stream.symbolic.items = (before ++ input.items.reverse) ++
      .label (labelAt input.fresh) :: (rest ++ after) := by
    simp only [items, shape, List.append_assoc, List.cons_append]
  rw [shape] at gathered
  apply target_label (embedded.2 _ member) rfl rfl rfl
  simpa only [position, rootSymbolic, Nat.zero_add, Std.TreeMap.Raw.get?_eq_getElem?] using
    gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered

#print axioms Path.execute
#print axioms statement_target
end Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
