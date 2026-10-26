import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.ControlRoute

/-!
[observed] Syntax port of `S4Homes/R3/Data/Embedded.lean` to the atomic recipe builder.

[inferred] Writer-state embeddings retain both the global item stream and
symbolic metadata. Prefix states can be recovered across any proved Tail action.
-- @ref LLP 0002.003#34-producers — derive structural continuation labels from actual builder states.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok mapM_source relative_target source_root_mem)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure Embedded (stream : Stream image) (state : BuildState) : Prop where
  items : ∃ before after, stream.symbolic.items = before ++ state.items.reverse ++ after
  nodes : ∀ node ∈ state.nodes, node ∈ stream.symbolic.nodes

theorem Embedded.before {stream : Stream image} {action : Build α} (tail : Tail action)
    {input output : BuildState} {value : α} (run : action.run input = .ok (value, output))
    (embedded : Embedded stream output) : Embedded stream input := by
  obtain ⟨isolated, _, stateEq⟩ := isolate tail run
  obtain ⟨before, after, items⟩ := embedded.items
  refine ⟨⟨before, isolated.items.reverse++after, ?_⟩, ?_⟩
  · simp only [items, stateEq, appendTail, List.reverse_append, List.append_assoc]
  · intro node member
    apply embedded.nodes
    simp only [stateEq, appendTail, List.mem_append]
    exact Or.inr member

theorem Embedded.marked {stream : Stream image} {state : BuildState}
    (embedded : Embedded stream state) (label : Encode.Label) (member : .label label ∈ state.items) :
    ∃ offset, stream.labels.get? label = some offset := by
  have inStream : .label label ∈ stream.symbolic.items := by
    obtain ⟨before, after, items⟩ := embedded.items
    rw [items]
    exact List.mem_append_left _ (List.mem_append_right _ (List.mem_reverse.mpr member))
  exact markedLabel_some Std.TreeMap.Raw.WF.empty stream.gathered inStream

theorem Embedded.consecutive {stream : Stream image} {state : BuildState}
    (embedded : Embedded stream state) (first second : Encode.Label) (before after : List Encode.Item)
    (items : state.items.reverse = before ++ .label first :: .label second :: after) :
    stream.labels.get? first = stream.labels.get? second := by
  obtain ⟨globalBefore, globalAfter, global⟩ := embedded.items
  apply consecutive_labels (globalBefore++before) (after++globalAfter)
  simp only [global, items, List.append_assoc, List.cons_append]

theorem Embedded.next {stream : Stream image} {input output : BuildState}
    (embedded : Embedded stream output) (first second : Encode.Label) (rest : List Encode.Item)
    (ended : input.items = .label first :: rest)
    (started : ∃ trailing, output.items.reverse = input.items.reverse ++ .label second :: trailing) :
    stream.labels.get? first = stream.labels.get? second := by
  obtain ⟨trailing, items⟩ := started
  apply embedded.consecutive first second rest.reverse trailing
  simp only [items, ended, List.reverse_cons, List.append_assoc, List.singleton_append]

theorem statement_end {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {input output : BuildState}
    (run : (S4Homes.recipeStatement ctx path exits continuation stmt).run input = .ok ((), output)) :
    ∃ core, (statementCore ctx path exits continuation stmt).run (prefixState ctx path exits stmt input) = .ok ((), core) ∧
      output = {core with items := .label (labelAt (input.fresh+1)) :: core.items} := by
  have body := statement_body_run run
  rw [StateT.run_bind] at body
  obtain ⟨pair, coreRun, marked⟩ := (bind_ok _ _ _).mp body
  rcases pair with ⟨unitResult, core⟩
  cases unitResult
  exact ⟨core, coreRun, (congrArg Prod.snd (Except.ok.inj marked)).symm⟩

theorem TargetAt.direct {stream : Stream image} {fn : Function} {tail : List ControlPoint}
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn)
    (symbolic : SymbolicNode) (included : symbolic ∈ stream.symbolic.nodes)
    (function : symbolic.function = fn.name) (path : symbolic.path = source.path)
    (point : symbolic.source = source.source) (matched : MatchesPoints source tail)
    (label : Encode.Label) (same : label = symbolic.startLabel)
    (existsLabel : ∃ offset, stream.labels.get? label = some offset) : TargetAt stream fn tail label := by
  obtain ⟨offset, lookup⟩ := existsLabel
  exact ⟨offset, lookup, source, member, symbolic, included, function, path, point, matched,
    offset, by simpa only [← same] using lookup, Route.refl offset⟩

theorem root_target {stream : Stream image} {ctx : Context} {path : List Nat} {tail : List ControlPoint}
    {exits : Exits} {continuation : ControlPoint} {stmt : Stmt} {input output : BuildState}
    (run : (S4Homes.recipeStatement ctx path exits continuation stmt).run input = .ok ((), output))
    (embedded : Embedded stream output)
    (source : (⟨path, .statement stmt, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn) :
    TargetAt stream ctx.fn (.statement stmt::tail) (labelAt input.fresh) := by
  obtain ⟨member, trailing, items⟩ := statement_root_all run
  refine TargetAt.direct ⟨path, .statement stmt, tail⟩ source (rootSymbolic ctx path exits stmt input.fresh)
    (embedded.nodes _ member) rfl rfl rfl rfl _ rfl ?_
  apply embedded.marked
  apply List.mem_reverse.mp
  rw [items]
  simp

#print axioms root_target
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
