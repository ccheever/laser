import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Branch
import S4Homes.Recipe.Data.Shape

/-!
[observed] Syntax port of `S4Homes/R3/Data/ControlRoute.lean` to the atomic recipe builder.

[inferred] A continuation corridor contains only certified unconditional
branches and zero-word label transitions. Its execution preserves DataRel.
-- @ref LLP 0002.003#34-producers — execute enclosing joins before establishing the complete successor control context.2.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok mapM_source relative_target source_root_mem)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

inductive Route (image : Image) : Nat → Nat → Prop where
  | refl (offset : Nat) : Route image offset offset
  | jump (index destination : Nat)
      (member : image.intentions[index]? = some (.branch false
        (BitVec.ofInt 64 ((destination : Int) - 4*index)))) : Route image (4*index) destination
  | trans {first middle last : Nat} : Route image first middle → Route image middle last → Route image first last

theorem Route.execute {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {start finish : Nat} (route : Route image start finish) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 finish := by
  induction route generalizing s with
  | refl offset => exact ⟨s, Word.Segment.refl image s, data, pc⟩
  | jump index destination member =>
    obtain ⟨segment, data⟩ := control_instruction data (.branch _) index member pc
    refine ⟨_, segment, data, ?_⟩
    change s.machine.pc+BitVec.ofInt 64 ((destination : Int)-4*index) = _
    rw [pc]
    exact relative_target a.imageBase (4*index) destination
  | trans first second ihFirst ihSecond =>
    obtain ⟨middle, firstPath, related, pc⟩ := ihFirst s data pc
    obtain ⟨t, lastPath, related, pc⟩ := ihSecond middle related pc
    exact ⟨t, firstPath.trans lastPath, related, pc⟩

def MatchesPoints (source : ControlContext.Node) (tail : List ControlPoint) : Prop :=
  match source.source with
  | .endFunction => tail = []
  | point => tail = point::source.tail

def Target (stream : Stream image) (fn : Function) (tail : List ControlPoint) (offset : Nat) : Prop :=
  ∃ source ∈ ControlContext.function fn, ∃ symbolic ∈ stream.symbolic.nodes,
    symbolic.function = fn.name ∧ symbolic.path = source.path ∧ symbolic.source = source.source ∧
    MatchesPoints source tail ∧ ∃ destination,
      stream.labels.get? symbolic.startLabel = some destination ∧ Route image offset destination

def TargetAt (stream : Stream image) (fn : Function) (tail : List ControlPoint) (label : Encode.Label) : Prop :=
  ∃ offset, stream.labels.get? label = some offset ∧ Target stream fn tail offset

theorem TargetAt.same {stream : Stream image} {fn : Function} {tail : List ControlPoint}
    {first second : Encode.Label} (same : stream.labels.get? first = stream.labels.get? second)
    (target : TargetAt stream fn tail second) : TargetAt stream fn tail first := by
  obtain ⟨offset, lookup, target⟩ := target
  exact ⟨offset, same.trans lookup, target⟩

theorem TargetAt.jump {stream : Stream image} {fn : Function} {tail : List ControlPoint}
    (first second : Encode.Label) (before after : List Encode.Item)
    (items : stream.symbolic.items = before ++ .label first :: .branch false second :: after)
    (target : TargetAt stream fn tail second) : TargetAt stream fn tail first := by
  obtain ⟨destination, lookup, source, hs, symbolic, hm, function, path, point, matched, final, start, route⟩ := target
  have atFirst : stream.labels.get? first = some (itemBytes before) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?] using
      gatherLabels_mark before _ first stream.labels stream.endByte (by simpa only [items] using stream.gathered)
  obtain ⟨index, length, member⟩ := branch_at stream (before++[.label first]) after second destination
    (by simp only [items, List.append_assoc, List.singleton_append]) lookup
  simp only [itemBytes_append, itemBytes, Nat.add_zero] at length member
  refine ⟨itemBytes before, atFirst, source, hs, symbolic, hm, function, path, point, matched, final, start, ?_⟩
  rw [length] at member ⊢
  exact .trans (.jump index destination member) route

theorem consecutive_labels {stream : Stream image} {first second : Encode.Label}
    (before after : List Encode.Item)
    (items : stream.symbolic.items = before ++ .label first :: .label second :: after) :
    stream.labels.get? first = stream.labels.get? second := by
  have firstLookup := gatherLabels_mark before (.label second::after) first stream.labels stream.endByte
    (by simpa only [items] using stream.gathered)
  have secondLookup := gatherLabels_mark (before++[.label first]) after second stream.labels stream.endByte
    (by simpa only [items, List.append_assoc, List.singleton_append, List.cons_append, List.nil_append] using stream.gathered)
  simp only [itemBytes_append, itemBytes, Nat.add_zero] at secondLookup
  simpa only [Std.TreeMap.Raw.get?_eq_getElem?] using firstLookup.trans secondLookup.symm

theorem TargetAt.stateRel {p : Program} {candidate : AllocationCandidate} {image : Image}
    (_static : Static atomicWide p candidate image) {stream : Stream image} {fn : Function} {a : EntryInput}
    {ir : Config} {s : FragmentV1Machine.State} (lookup : p.function ir.frame.function = .ok fn)
    (function : fn.name = ir.frame.function) (todo : List Task)
    (target : TargetAt stream fn (todo.map ControlContext.point) label)
    (data : DataRel p image a ir s) (pc : stream.labels.get? label = some offset)
    (atPC : s.machine.pc = a.imageBase+BitVec.ofNat 64 offset) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a {ir with todo} t := by
  obtain ⟨start, startLookup, source, member, symbolic, symbolicMember, symbolicFn, symbolicPath,
    symbolicPoint, matched, finish, finishLookup, route⟩ := target
  have startEq : start = offset := Option.some.inj (startLookup.symm.trans pc)
  subst start
  obtain ⟨t, segment, related, endPC⟩ := route.execute s data atPC
  obtain ⟨node, nodeMember, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes symbolicMember
  have nodeStart := Option.some.inj ((resolveNode_start resolved).symm.trans finishLookup)
  have key := resolveNode_key resolved
  have nodeFn : node.function = ir.frame.function := (congrArg Prod.fst key).trans (symbolicFn.trans function)
  have nodePath : node.path = source.path := (congrArg (fun key : Simulation.Statements.NodeKey => key.2.1) key).trans symbolicPath
  have nodeSource : node.source = source.source := (congrArg (fun key : Simulation.Statements.NodeKey => key.2.2) key).trans symbolicPoint
  have matching : source.matches todo := by
    cases point : source.source <;>
      simp only [MatchesPoints, ControlContext.Node.matches, point] at matched ⊢
    all_goals first | exact matched | exact List.map_eq_nil_iff.mp matched
  have current : ControlContext.Current p image a {ir with todo} t :=
    ⟨fn, lookup, source, member, node, nodeMember, nodeFn, nodePath, nodeSource, matching,
      by simpa only [nodeStart] using endPC⟩
  exact ⟨t, segment, R3.dataRel_relabel related todo current⟩

#print axioms Route.execute
#print axioms TargetAt.stateRel
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
