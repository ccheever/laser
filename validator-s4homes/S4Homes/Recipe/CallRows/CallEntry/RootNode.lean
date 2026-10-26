import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Syntax

/-!
[inferred] The callee body starts at its root recipeStatement's own zero-size
label. Its metadata is retained by subsequent construction and resolved in
the same global label map as the recipeCall and prologue.
-- @ref LLP 0002.003#34-producers — connect the actual prologue endpoint to complete callee control.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option backward.isDefEq.respectTransparency true
set_option maxHeartbeats 1500000
attribute [local irreducible] recipeStatement recipeExpression Tail

theorem statement_root_run (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) (fresh : Nat) (output : BuildState)
    (run : (recipeStatement ctx path exits continuation stmt).run {fresh} = .ok ((), output)) :
    ∃ start finish suffix, output.items.reverse = .label start :: suffix ∧
      (⟨ctx.fn.name, path, .statement stmt, start, finish, exits.returned, exits.broken, exits.continued⟩ : SymbolicNode) ∈ output.nodes := by
  rw [recipeStatement.eq_def] at run
  obtain ⟨start, s1, r1, run⟩ := run_bind_ok run
  obtain ⟨finish, s2, r2, run⟩ := run_bind_ok run
  obtain ⟨u3, s3, r3, run⟩ := run_bind_ok run
  obtain ⟨u4, s4, r4, run⟩ := run_bind_ok run
  cases u3; cases u4
  obtain ⟨suffix, suffixRun, outputEq⟩ := isolate (h := run) (by
    cases stmt
    all_goals
      repeat' first
        | exact tail_pure _
        | exact tail_emit _
        | exact tail_lift _
        | exact tail_error _
        | exact tail_statement _ _ _ _ _
        | exact tail_expression _ _ _
        | exact tail_slot _ _ _ _
        | exact tail_call _ _ _ _ _ _
        | exact tail_writeHome _ _ _ _
        | exact tail_fieldAddress _ _ _ _
        | exact tail_memoryAt _ _ _ _ _
        | exact tail_freshLabel
        | exact tail_addNode _ _ _ _ _ _
        | refine tail_forIn _ _ _ (fun value acc => ?_)
        | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)
        | split)
  cases r1; cases r2; cases r3; cases r4
  refine ⟨"L" ++ toString fresh, "L" ++ toString (fresh + 1), suffix.items.reverse, ?_, ?_⟩
  · simp only [outputEq, appendTail, List.reverse_append, List.reverse_cons, List.reverse_nil,
      List.nil_append, List.singleton_append]
  · rw [outputEq]
    exact List.mem_append_right _ List.mem_cons_self

theorem statement_window_root (whole : BuildState) (image : Image) (labels : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (nodes : whole.nodes.mapM (resolveNode labels) = .ok image.nodes)
    (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint) (stmt : Stmt)
    (start finish : Nat) (window : Window whole (recipeStatement ctx path exits continuation stmt) start finish) :
    ∃ node ∈ image.nodes, node.function = ctx.fn.name ∧ node.path = path ∧
      node.source = .statement stmt ∧ node.code.startByte = start := by
  obtain ⟨fresh, value, output, before, after, run, items, startAt, _, subset, _⟩ := window
  cases value
  obtain ⟨first, last, suffix, outputItems, rootMember⟩ := statement_root_run ctx path exits continuation stmt fresh output run
  have wholeItems : whole.items = before ++ .label first :: (suffix ++ after) := by
    simpa only [outputItems, List.append_assoc, List.cons_append] using items
  have labelAt := gatherLabels_mark before (suffix ++ after) first labels bytes (wholeItems ▸ gathered)
  obtain ⟨node, member, resolved⟩ := mapM_image nodes
    ⟨ctx.fn.name, path, .statement stmt, first, last, exits.returned, exits.broken, exits.continued⟩
    (subset _ rootMember)
  obtain ⟨function, pathEq, point, label⟩ := resolved_node_fields labels _ node resolved
  refine ⟨node, member, function, pathEq, point, ?_⟩
  exact (Option.some.inj (label.symm.trans labelAt)).trans startAt.symm

theorem body_root (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (syn : Syntax p image a ir s destinations name args tail) :
    ∃ node ∈ image.nodes, node.function = name ∧ node.path = [] ∧
      node.source = .statement syn.fn.body ∧ node.code.startByte = syn.bodyStart := by
  obtain ⟨whole, labels, bytes, all, lowered, gathered, pools, resolved, nodes, calls⟩ := static_resolution p candidate image static
  have lowered : recipeProgram atomicWide p image.allocation = .ok whole := by simpa only [static.allocationIdentity] using lowered
  have wholeEq : whole = syn.whole := Except.ok.inj (lowered.symm.trans syn.lowered)
  subst whole
  have labelsEq : labels = syn.labels := congrArg Prod.fst (Except.ok.inj (gathered.symm.trans syn.gathered))
  subst labels
  let ctx := syn.bodyContext
  let exits : Exits := ⟨returnLabel ctx.fn.name, returnLabel ctx.fn.name, returnLabel ctx.fn.name⟩
  have body := syn.bodyWindow
  unfold bodyAndEgress at body
  obtain ⟨_, statementEnd, statementWindow, _⟩ := window_bind syn.whole _ _ (tail_statement _ _ _ _ _)
    (fun _ => tail_bind _ _ (tail_emit _) (fun _ => tail_bind _ _ (tail_addNode _ _ _ _ _ _)
      (fun _ => tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_emit _)))) syn.bodyStart syn.bodyFinish body
  obtain ⟨node, member, function, path, source, start⟩ := statement_window_root syn.whole image syn.labels syn.bytes syn.gathered
    nodes ctx [] exits .endFunction ctx.fn.body syn.bodyStart statementEnd statementWindow
  exact ⟨node, member, function.trans ((congrArg Function.name syn.bodyBuilt.function).trans syn.fnName), path,
    by simpa only [ctx, syn.bodyBuilt.function] using source, start⟩

#print axioms statement_root_run
#print axioms body_root
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
