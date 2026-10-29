/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataControl.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedControl
import S4Homes.Recipe.Data.ControlRoute

/-!
[inferred] Data continuation corridors use only branches and labels. Strengthen
execution and target packaging while retaining the existing syntax evidence.
-- @ref LLP 0002.003#34-producers — retain public scope through data continuations.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Simulation.Statements (mapM_source relative_target)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem route (frame codeBase : Addr) {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {start finish : Nat} (route : S4Homes.Recipe.Data.Route image start finish) (source : FragmentV1Machine.State)
    (data : S4Homes.R3.DataRel p image a ir source) (pc : source.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ target, PublicSegments.Segment image frame codeBase source target ∧ S4Homes.R3.DataRel p image a ir target ∧
      target.machine.pc = a.imageBase+BitVec.ofNat 64 finish := by
  induction route generalizing source with
  | refl offset => exact ⟨source,PublicSegments.refl image frame codeBase source,data,pc⟩
  | jump index destination member =>
    obtain ⟨segment,data⟩ := ScopedControl.instruction data (.branch _) index member pc frame codeBase
    refine ⟨_,segment,data,?_⟩
    change source.machine.pc+BitVec.ofInt 64 ((destination : Int)-4*index) = _
    rw [pc]
    exact relative_target a.imageBase (4*index) destination
  | trans first second ihFirst ihSecond =>
    obtain ⟨middle,prefix_,related,pc⟩ := ihFirst source data pc
    obtain ⟨target,suffix,related,pc⟩ := ihSecond middle related pc
    exact ⟨target,PublicSegments.trans prefix_ suffix,related,pc⟩

theorem target_stateRel (frame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (_static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) {stream : Stream image} {fn : Function} {a : EntryInput}
    {ir : Config} {s : FragmentV1Machine.State} (lookup : p.function ir.frame.function = .ok fn)
    (function : fn.name = ir.frame.function) (todo : List Task)
    (target : TargetAt stream fn (todo.map ControlContext.point) label)
    (data : DataRel p image a ir s) (pc : stream.labels.get? label = some offset)
    (atPC : s.machine.pc = a.imageBase+BitVec.ofNat 64 offset) :
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.StateRel p image a {ir with todo} t := by
  obtain ⟨start, startLookup, source, member, symbolic, symbolicMember, symbolicFn, symbolicPath,
    symbolicPoint, matched, finish, finishLookup, route⟩ := target
  have startEq : start = offset := Option.some.inj (startLookup.symm.trans pc)
  subst start
  obtain ⟨t, segment, related, endPC⟩ := SClean.Split.Values.Source.ScopedData.route frame codeBase route s data atPC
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

#print axioms route
#print axioms target_stateRel
end SClean.Split.Values.Source.ScopedData
