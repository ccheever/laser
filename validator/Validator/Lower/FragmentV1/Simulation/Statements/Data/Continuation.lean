import Validator.Lower.FragmentV1.Simulation.Statements.Data.FunctionContinuation

/-!
[inferred] Close a completed data recipe at the continuation belonging to
its exact source path. The entire source tail is retained in the destination.
-- @ref LLP 0002.003#34-producers — compose data effects with certified enclosing control corridors.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem resume_data {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (node : NodeBoundary) (member : node ∈ image.nodes) (function : node.function = ir.frame.function)
    (stmt : Stmt) (point : node.source = .statement stmt) (selected : DataStatement stmt)
    (sourceAtPath : SourceAtPath p ir stmt node.path) (rest : List Task)
    (todo : ir.todo = .stmt stmt::rest) (data : DataRel p image a ir s)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength)) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a {ir with todo := rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, sourcePath, sourcePoint, matched⟩ := sourceAtPath
  obtain ⟨stream, symbolic, symbolicMember, symbolicFunction, symbolicPath, symbolicSource, target⟩ :=
    function_resumptions static lookup source sourceMember stmt sourcePoint selected
  obtain ⟨actual, actualMember, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes symbolicMember
  have fnName := (Simulation.Frames.function_lookup p ir.frame.function fn lookup).2
  have sameKey : resolvedKey actual = resolvedKey node := by
    rw [resolveNode_key resolved]
    simp only [nodeKey, resolvedKey, symbolicFunction, symbolicPath, symbolicSource,
      sourcePath, sourcePoint, function, fnName, point]
  have same := node_unique static actualMember member sameKey
  subst actual
  have tail : rest.map ControlContext.point = source.tail := by
    simpa only [ControlContext.Node.matches, sourcePoint, todo, List.map_cons, ControlContext.point,
      List.cons.injEq, true_and] using matched
  have target : TargetAt stream fn (rest.map ControlContext.point) symbolic.endLabel := tail.symm ▸ target
  exact TargetAt.stateRel static lookup fnName rest target data (resolveNode_finish resolved) pc

theorem assign_step {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    {a : EntryInput} {ir next : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (destination : Name) (expr : Expr) (rest : List Task)
    (todo : ir.todo = .stmt (.assign destination expr)::rest) (stepped : step p ir = .next next) :
    ∃ t, Word.Segment image s t ∧ StateRel p image a next t := by
  obtain ⟨value, state, evaluated, written, nextEq⟩ := assign_source p ir next rest destination expr (by simpa only [← todo] using stepped)
  obtain ⟨middle, node, member, function, point, segment, data, pc, source⟩ :=
    assignment_data static expressions related destination expr rest todo value state evaluated written
  obtain ⟨t, suffix, related⟩ := resume_data static (ir := {ir with state}) node member function (.assign destination expr) point
    (.assign ..) source rest todo data pc
  exact ⟨t, segment.trans suffix, by simpa only [nextEq] using related⟩

#print axioms assign_step
end Validator.Lower.FragmentV1.Simulation.Statements.Data
