/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataContinuation.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedDataControl
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.FunctionContinuation
import S4Homes.Recipe.Data.GlobalNodes

namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (mapM_source)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

/-!
[observed] Syntax port of `S4Homes/R3/Data/Continuation.lean` to the atomic recipe builder.

[observed] S3's complete-continuation assembly over the actual configured
sequence, conditional and loop corridors.
-- @ref LLP 0002.003#34-producers — execute configured joins without losing pending source tasks.
-/
theorem resume_data (frame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (node : NodeBoundary) (member : node ∈ image.nodes) (function : node.function = ir.frame.function)
    (stmt : Stmt) (point : node.source = .statement stmt) (selected : DataStatement stmt)
    (sourceAtPath : SourceAtPath p ir stmt node.path) (rest : List Task)
    (todo : ir.todo = .stmt stmt::rest) (data : DataRel p image a ir s)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength)) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.StateRel p image a {ir with todo := rest} t := by
  obtain ⟨fn, lookup, source, sourceMember, sourcePath, sourcePoint, matched⟩ := sourceAtPath
  obtain ⟨stream, symbolic, symbolicMember, symbolicFunction, symbolicPath, symbolicSource, target⟩ :=
    function_resumptions static lookup source sourceMember stmt sourcePoint selected
  obtain ⟨actual, actualMember, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes symbolicMember
  have fnName := (Simulation.Frames.function_lookup p ir.frame.function fn lookup).2
  have sameKey : resolvedKey actual = resolvedKey node := by
    change Simulation.Statements.resolvedKey actual = Simulation.Statements.resolvedKey node
    rw [resolveNode_key resolved]
    simp only [Simulation.Statements.nodeKey, toS3Node, Simulation.Statements.resolvedKey, symbolicFunction, symbolicPath, symbolicSource,
      sourcePath, sourcePoint, function, fnName, point]
  have same := node_unique static actualMember member sameKey
  subst actual
  have tail : rest.map ControlContext.point = source.tail := by
    simpa only [ControlContext.Node.matches, sourcePoint, todo, List.map_cons, ControlContext.point,
      List.cons.injEq, true_and] using matched
  have target : TargetAt stream fn (rest.map ControlContext.point) symbolic.endLabel := tail.symm ▸ target
  exact target_stateRel frame codeBase static lookup fnName rest target data (resolveNode_finish resolved) pc

#print axioms resume_data
end SClean.Split.Values.Source.ScopedData
