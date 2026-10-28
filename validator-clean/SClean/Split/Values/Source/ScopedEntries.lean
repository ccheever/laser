/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedEntries.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedControl
import S4Homes.Recipe.Control.Extraction
import S4Homes.Recipe.Control.Unique
import S4Homes.R3.Control.Adjacent
import S4Homes.R3.Control.Branch
import S4Homes.Recipe.Control.EntryShapes
import Validator.Lower.FragmentV1.Simulation.Statements.ControlOccurrences
import Validator.Lower.FragmentV1.Simulation.Statements.LoopHeadSource
import Validator.Lower.FragmentV1.Simulation.Statements.LoopNextSource
import S4Homes.R3.Control.Entries
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[inferred] Strengthen the existing atomic structural entry proofs to retain
public scope. Syntax and full home-relation arguments are reused unchanged;
only the segment constructors and the branch primitive are strengthened.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace SClean.Split.Values.Source.ScopedEntries
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open FragmentV1Alloc
open S4Homes S4Homes.Recipe.Control
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
open S4Homes.Recipe.Control
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 300000

theorem seq_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) (frame codeBase : Addr) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (first second : Stmt) (rest : List Task)
    (todo : ir.todo = .stmt (.seq first second)::rest) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧
      S4Homes.StateRel p image a {ir with todo := .stmt first :: .stmt second :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement (.seq first second) :=
    point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := S4Homes.Recipe.Control.statement_of_occurs h lookup atPath
  obtain ⟨parentMember, childMember, trailing, shape⟩ := S4Homes.Recipe.Control.seq_roots run
  obtain ⟨parent, parentInImage, parentResolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes
    (included _ parentMember)
  obtain ⟨child, childInImage, childResolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes
    (included _ childMember)
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [R3.Control.resolveNode_key parentResolved]
    simp only [resolvedKey, R3.Control.nodeKey, S4Homes.Recipe.Control.rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point]
  have parentEq := S4Homes.Recipe.Control.node_unique h currentMember parentInImage sameKey
  have gathered : gatherLabels (before ++ .label (S4Homes.Recipe.Control.labelAt fresh) ::
      .label (S4Homes.Recipe.Control.labelAt (fresh+2)) :: (trailing++after)) 0 {} = .ok (stream.labels, stream.endByte) := by
    have sameItems : stream.symbolic.items = before ++ .label (S4Homes.Recipe.Control.labelAt fresh) ::
        .label (S4Homes.Recipe.Control.labelAt (fresh+2)) :: (trailing++after) := by
      simp only [items, shape, List.append_assoc, List.cons_append]
    simpa only [sameItems] using stream.gathered
  obtain ⟨prior, start, priorGathered, labelsGathered⟩ := R3.Control.gatherLabels_split (head := before) gathered
  have priorWF := (R3.Control.gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty priorGathered).1
  have sameLabels := R3.Control.gatherLabels_consecutive priorWF labelsGathered
  have sameStart : parent.code.startByte = child.code.startByte := by
    apply Option.some.inj
    exact (R3.Control.resolveNode_start parentResolved).symm.trans (sameLabels.trans (R3.Control.resolveNode_start childResolved))
  have childKey := R3.Control.resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.2.1
  have childPath : child.path = source.path++[0] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .statement first := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .stmt first :: .stmt second :: rest} s := by
    refine ⟨fn, lookup, ⟨source.path++[0], .statement first, .statement second::source.tail⟩,
      seq_source_child fn source first second sourceMember point, child, childInImage,
      childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail]
    · rw [parentEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, PublicSegments.refl image frame codeBase s, R3.stateRel_relabel related _ target⟩

#print axioms seq_entry
end SClean.Split.Values.Source.ScopedEntries

namespace SClean.Split.Values.Source.ScopedEntries
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open FragmentV1Alloc
open S4Homes S4Homes.Recipe.Control
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
open S4Homes.Recipe.Control
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 300000

theorem ite_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) (frame codeBase : Addr) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep yes no : Stmt) (condition : Expr) (rest : List Task)
    (todo : ir.todo = .stmt (.ite prep condition yes no)::rest) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧
      S4Homes.StateRel p image a {ir with todo := .stmt prep :: .branch condition yes no :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement (.ite prep condition yes no) :=
    point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := S4Homes.Recipe.Control.statement_of_occurs h lookup atPath
  obtain ⟨parentMember, childMember, trailing, shape⟩ := S4Homes.Recipe.Control.ite_roots run
  have shapeItems : stream.symbolic.items = before ++
      .label (S4Homes.Recipe.Control.rootSymbolic ctx source.path exits (.ite prep condition yes no) fresh).startLabel ::
      .label (S4Homes.Recipe.Control.rootSymbolic ctx (source.path++[0]) exits prep (fresh+5)).startLabel :: (trailing++after) := by
    simp only [S4Homes.Recipe.Control.rootSymbolic, items, shape, List.append_assoc, List.cons_append]
  obtain ⟨parent, child, parentInImage, childInImage, parentResolved, childResolved, sameStart⟩ :=
    R3.Control.adjacent_nodes stream (S4Homes.Recipe.Control.rootSymbolic ctx source.path exits (.ite prep condition yes no) fresh) (S4Homes.Recipe.Control.rootSymbolic ctx (source.path++[0]) exits prep (fresh+5))
      (included _ parentMember) (included _ childMember) before (trailing++after) shapeItems
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [R3.Control.resolveNode_key parentResolved]
    simp only [resolvedKey, R3.Control.nodeKey, S4Homes.Recipe.Control.rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point]
  have parentEq := S4Homes.Recipe.Control.node_unique h currentMember parentInImage sameKey
  have childKey := R3.Control.resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.2.1
  have childPath : child.path = source.path++[0] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .statement prep := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .stmt prep :: .branch condition yes no :: rest} s := by
    refine ⟨fn, lookup, ⟨source.path++[0], .statement prep, .branch condition yes no::source.tail⟩,
      ite_source_child fn source prep condition yes no sourceMember point, child, childInImage,
      childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail]
    · rw [parentEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, PublicSegments.refl image frame codeBase s, R3.stateRel_relabel related _ target⟩


theorem while_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) (frame codeBase : Addr) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn) (rest : List Task)
    (todo : ir.todo = .stmt (.while prep condition ann body)::rest) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧
      S4Homes.StateRel p image a {ir with todo := .loopHead prep condition ann body none :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement (.while prep condition ann body) :=
    point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := S4Homes.Recipe.Control.statement_of_occurs h lookup atPath
  obtain ⟨parentMember, childMember, trailing, shape⟩ := S4Homes.Recipe.Control.while_roots run
  have shapeItems : stream.symbolic.items = before ++
      .label (S4Homes.Recipe.Control.rootSymbolic ctx source.path exits (.while prep condition ann body) fresh).startLabel ::
      .label (S4Homes.Recipe.Control.headSymbolic ctx source.path exits prep condition ann body fresh).startLabel :: (trailing++after) := by
    simp only [S4Homes.Recipe.Control.rootSymbolic, S4Homes.Recipe.Control.headSymbolic, items, shape, List.append_assoc, List.cons_append]
  obtain ⟨parent, child, parentInImage, childInImage, parentResolved, childResolved, sameStart⟩ :=
    R3.Control.adjacent_nodes stream (S4Homes.Recipe.Control.rootSymbolic ctx source.path exits (.while prep condition ann body) fresh) (S4Homes.Recipe.Control.headSymbolic ctx source.path exits prep condition ann body fresh)
      (included _ parentMember) (included _ childMember) before (trailing++after) shapeItems
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [R3.Control.resolveNode_key parentResolved]
    simp only [resolvedKey, R3.Control.nodeKey, S4Homes.Recipe.Control.rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point]
  have parentEq := S4Homes.Recipe.Control.node_unique h currentMember parentInImage sameKey
  have childKey := R3.Control.resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.2.1
  have childPath : child.path = source.path++[0] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .loopHead prep condition ann body := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .loopHead prep condition ann body none :: rest} s := by
    refine ⟨fn, lookup, ⟨source.path++[0], .loopHead prep condition ann body, source.tail⟩,
      while_source_head fn source prep condition ann body sourceMember point, child, childInImage,
      childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail]
    · rw [parentEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, PublicSegments.refl image frame codeBase s, R3.stateRel_relabel related _ target⟩


#print axioms ite_entry
#print axioms while_entry
end SClean.Split.Values.Source.ScopedEntries

namespace SClean.Split.Values.Source.ScopedEntries
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open FragmentV1Alloc
open S4Homes S4Homes.Recipe.Control
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
open S4Homes.Recipe.Control
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 300000

theorem loop_head_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) (frame codeBase : Addr) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (previous : Option (List Nat)) (rest : List Task)
    (todo : ir.todo = .loopHead prep condition ann body previous::rest) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧
      S4Homes.StateRel p image a {ir with todo := .stmt prep :: .loopTest prep condition ann body previous :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopHead prep condition ann body := point_eq_head _ _ _ head
  obtain ⟨parentSource, parentSourceMember, parentPoint, parentPath, parentTail⟩ :=
    loop_head_parent fn source prep body condition ann sourceMember point
  have atPath := function_at_node parentSourceMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, isolated, before, after,
    context, run, items, included⟩ := S4Homes.Recipe.Control.statement_of_occurs h lookup atPath
  obtain ⟨headerMember, childMember, trailing, shape⟩ := S4Homes.Recipe.Control.while_prep_roots run
  have shapeItems : stream.symbolic.items = (before++[.label (S4Homes.Recipe.Control.labelAt fresh)]) ++
      .label (S4Homes.Recipe.Control.headSymbolic ctx parentSource.path exits prep condition ann body fresh).startLabel ::
      .label (S4Homes.Recipe.Control.prepSymbolic ctx parentSource.path exits prep fresh).startLabel :: (trailing++after) := by
    simp only [S4Homes.Recipe.Control.headSymbolic, S4Homes.Recipe.Control.prepSymbolic, S4Homes.Recipe.Control.rootSymbolic, items, shape, List.append_assoc, List.cons_append, List.nil_append]
  obtain ⟨header, child, headerInImage, childInImage, headerResolved, childResolved, sameStart⟩ :=
    R3.Control.adjacent_nodes stream (S4Homes.Recipe.Control.headSymbolic ctx parentSource.path exits prep condition ann body fresh)
      (S4Homes.Recipe.Control.prepSymbolic ctx parentSource.path exits prep fresh) (included _ headerMember) (included _ childMember)
      (before++[.label (S4Homes.Recipe.Control.labelAt fresh)]) (trailing++after) shapeItems
  have sameKey : resolvedKey current = resolvedKey header := by
    rw [R3.Control.resolveNode_key headerResolved]
    simp only [resolvedKey, R3.Control.nodeKey, S4Homes.Recipe.Control.headSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point, parentPath]
  have headerEq := S4Homes.Recipe.Control.node_unique h currentMember headerInImage sameKey
  have childKey := R3.Control.resolveNode_key childResolved
  have childFunction : child.function = ir.frame.function := by
    have key := congrArg Prod.fst childKey
    exact key.trans context.2.2.2.2.1
  have childPath : child.path = parentSource.path++[1] := congrArg (fun key : NodeKey => key.2.1) childKey
  have childSource : child.source = .statement prep := congrArg (fun key : NodeKey => key.2.2) childKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .stmt prep :: .loopTest prep condition ann body previous :: rest} s := by
    refine ⟨fn, lookup, ⟨parentSource.path++[1], .statement prep, .loopTest prep condition ann body::parentSource.tail⟩,
      loop_head_prep fn parentSource prep body condition ann parentSourceMember parentPoint,
      child, childInImage, childFunction, childPath, childSource, ?_, ?_⟩
    · simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail, parentTail]
    · rw [headerEq] at pc
      exact pc.trans (congrArg (fun offset => a.imageBase + BitVec.ofNat 64 offset) sameStart)
  exact ⟨s, PublicSegments.refl image frame codeBase s, R3.stateRel_relabel related _ target⟩

#print axioms loop_head_entry
end SClean.Split.Values.Source.ScopedEntries

namespace SClean.Split.Values.Source.ScopedEntries
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open FragmentV1Alloc
open S4Homes S4Homes.Recipe.Control
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
open S4Homes.Recipe.Control
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 300000

theorem loop_next_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Recipe.Static atomicWide p candidate image) (frame codeBase : Addr) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (rank : List Nat) (rest : List Task)
    (todo : ir.todo = .loopNext prep condition ann body rank::rest) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧
      S4Homes.StateRel p image a {ir with todo := .loopHead prep condition ann body (some rank) :: rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .loopNext prep condition ann body := point_eq_head _ _ _ head
  obtain ⟨parentSource, parentSourceMember, parentPoint, parentPath, parentTail⟩ :=
    loop_next_parent fn source prep body condition ann sourceMember point
  have atPath := function_at_node parentSourceMember parentPoint
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := S4Homes.Recipe.Control.statement_of_occurs h lookup atPath
  obtain ⟨headerMember, nextMember, prior, shape⟩ := S4Homes.Recipe.Control.while_next_roots run
  obtain ⟨header, headerInImage, headerResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ headerMember)
  obtain ⟨nextNode, nextInImage, nextResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ nextMember)
  have sameKey : resolvedKey current = resolvedKey nextNode := by
    rw [R3.Control.resolveNode_key nextResolved]
    simp only [resolvedKey, R3.Control.nodeKey, S4Homes.Recipe.Control.nextSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.2.1, point, parentPath]
  have nextEq := S4Homes.Recipe.Control.node_unique h currentMember nextInImage sameKey
  have gathered : gatherLabels ((before++prior) ++ .label (S4Homes.Recipe.Control.labelAt (fresh+4)) ::
      (.branch false (S4Homes.Recipe.Control.labelAt (fresh+2)) :: .label (S4Homes.Recipe.Control.labelAt (fresh+5)) :: .label (S4Homes.Recipe.Control.labelAt (fresh+1)) :: after)) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, shape, List.cons_append, List.nil_append, List.append_assoc] using stream.gathered
  have located : stream.labels.get? (S4Homes.Recipe.Control.labelAt (fresh+4)) = some (itemBytes (before++prior)) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using R3.Control.gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
  have nextStart : nextNode.code.startByte = itemBytes (before++prior) :=
    Option.some.inj ((R3.Control.resolveNode_start nextResolved).symm.trans located)
  have pcAt : s.machine.pc = a.imageBase + BitVec.ofNat 64 (itemBytes (before++prior)) := by
    rwa [nextEq, nextStart] at pc
  have branchItems : stream.symbolic.items = ((before++prior)++[.label (S4Homes.Recipe.Control.labelAt (fresh+4))]) ++
      .branch false (S4Homes.Recipe.Control.labelAt (fresh+2)) :: (.label (S4Homes.Recipe.Control.labelAt (fresh+5)) :: .label (S4Homes.Recipe.Control.labelAt (fresh+1)) :: after) := by
    simp only [items, shape, List.append_assoc, List.cons_append, List.nil_append]
  obtain ⟨index, byteIndex, instruction⟩ := R3.Control.branch_at stream
    ((before++prior)++[.label (S4Homes.Recipe.Control.labelAt (fresh+4))])
    (.label (S4Homes.Recipe.Control.labelAt (fresh+5)) :: .label (S4Homes.Recipe.Control.labelAt (fresh+1)) :: after)
    (S4Homes.Recipe.Control.labelAt (fresh+2)) header.code.startByte branchItems (R3.Control.resolveNode_start headerResolved)
  have branchBytes : itemBytes ((before++prior)++[.label (S4Homes.Recipe.Control.labelAt (fresh+4))]) = itemBytes (before++prior) := by
    rw [R3.Control.itemBytes_append]
    simp only [itemBytes, Nat.add_zero]
  rw [branchBytes] at byteIndex instruction
  have data : R3.DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨segment, nextData⟩ := ScopedControl.instruction data
    (.branch (BitVec.ofInt 64 ((header.code.startByte : Int) - itemBytes (before++prior)))) index instruction
    (by simpa only [byteIndex] using pcAt) frame codeBase
  let t := Word.exec (.branch false (BitVec.ofInt 64 ((header.code.startByte : Int) - itemBytes (before++prior)))) s
  have targetPC : t.machine.pc = a.imageBase + BitVec.ofNat 64 header.code.startByte := by
    change s.machine.pc + BitVec.ofInt 64 ((header.code.startByte : Int) - itemBytes (before++prior)) = _
    rw [pcAt]
    exact relative_target a.imageBase _ _
  have headerKey := R3.Control.resolveNode_key headerResolved
  have headerFunction : header.function = ir.frame.function := by
    have key := congrArg Prod.fst headerKey
    exact key.trans context.2.2.2.2.1
  have headerPath : header.path = parentSource.path++[0] := congrArg (fun key : NodeKey => key.2.1) headerKey
  have headerSource : header.source = .loopHead prep condition ann body := congrArg (fun key : NodeKey => key.2.2) headerKey
  have tail : rest.map ControlContext.point = source.tail := by
    simp only [ControlContext.Node.matches, point, todo, List.map_cons, ControlContext.point] at matching
    exact (List.cons.inj matching).2
  have target : ControlContext.Current p image a {ir with todo := .loopHead prep condition ann body (some rank)::rest} t := by
    refine ⟨fn, lookup, ⟨parentSource.path++[0], .loopHead prep condition ann body, parentSource.tail⟩,
      while_source_head fn parentSource prep condition ann body parentSourceMember parentPoint,
      header, headerInImage, headerFunction, headerPath, headerSource, ?_, targetPC⟩
    simp only [ControlContext.Node.matches, List.map_cons, ControlContext.point, tail, parentTail]
  exact ⟨t, segment, R3.dataRel_relabel nextData _ target⟩

#print axioms loop_next_entry
end SClean.Split.Values.Source.ScopedEntries
