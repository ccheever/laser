import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Nodes

/-!
[inferred] A recipeCall-node witness includes its complete structural tail and the
actual isolated builder run immediately after that node's start label.
-- @ref LLP 0002.003#34-producers — tie a recipeCall's structural node to its emitted setup.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

def Origin (ctx : Context) (scope : List ControlContext.Node) (items : List Item)
    (calls : List SymbolicCall) (node : SymbolicNode) : Prop :=
  ∀ destinations name args site,
    node.source = .statement (.call destinations name args site) →
    node.function = ctx.fn.name ∧
    ∃ source ∈ scope, source.path = node.path ∧ source.source = node.source ∧
      ∃ fresh output before after,
        (recipeCall ctx node.path (source.tail.headD .endFunction) destinations name args).run
          {fresh} = .ok ((), output) ∧
        items = before ++ .label node.startLabel :: (output.items.reverse ++ after) ∧
        ∀ recipeCall ∈ output.calls, recipeCall ∈ calls

theorem Origin.extend (ctx : Context) (scope : List ControlContext.Node)
    (items : List Item) (calls : List SymbolicCall) (node : SymbolicNode)
    (h : Origin ctx scope items calls node) (before after : List Item)
    (moreCalls : List SymbolicCall) (subset : ∀ recipeCall ∈ calls, recipeCall ∈ moreCalls) :
    Origin ctx scope (before ++ items ++ after) moreCalls node := by
  intro destinations name args site recipeCall
  obtain ⟨function, source, member, path, point, fresh, output, left, right, run, itemsEq, callSubset⟩ :=
    h destinations name args site recipeCall
  refine ⟨function, source, member, path, point, fresh, output,
    before ++ left, right ++ after, run, ?_, fun recipeCall member => subset recipeCall (callSubset recipeCall member)⟩
  simp only [itemsEq, List.append_assoc, List.cons_append]

def Good (ctx : Context) (scope : List ControlContext.Node) (state : BuildState) : Prop :=
  ∀ node ∈ state.nodes, Origin ctx scope state.items.reverse state.calls node

def Keeps (ctx : Context) (scope : List ControlContext.Node) (action : Build α) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    Good ctx scope input → Good ctx scope output

theorem Keeps.run {ctx : Context} {scope : List ControlContext.Node} {action : Build α}
    (h : Keeps ctx scope action) {input output : BuildState} {value : α}
    (run : action.run input = .ok (value, output)) (good : Good ctx scope input) :
    Good ctx scope output := h input value output run good

theorem keeps_noNodes (ctx : Context) (scope : List ControlContext.Node) (action : Build α)
    (tail : Tail action) (nodes : NoNodes action) : Keeps ctx scope action := by
  intro input value output run good node member
  rw [nodes input value output run] at member
  obtain ⟨isolated, _, same⟩ := isolate tail run
  have old := good node member
  have extended := Origin.extend ctx scope input.items.reverse input.calls node old [] isolated.items.reverse
    output.calls (by intro recipeCall member; rw [same]; exact List.mem_append_right _ member)
  simpa only [same, appendTail, List.reverse_append, List.nil_append] using extended

theorem keeps_bind (ctx : Context) (scope : List ControlContext.Node)
    (action : Build α) (next : α → Build β)
    (ha : Keeps ctx scope action) (hb : ∀ value, Keeps ctx scope (next value)) :
    Keeps ctx scope (action >>= next) := by
  intro input value output run good
  obtain ⟨first, middle, hfirst, hlast⟩ := run_bind_ok run
  exact hb first middle value output hlast (ha input first middle hfirst good)

theorem keeps_pure (ctx : Context) (scope : List ControlContext.Node) (value : α) :
    Keeps ctx scope (pure value) := keeps_noNodes ctx scope _ (tail_pure _) (nodes_pure _)

theorem keeps_emit (ctx : Context) (scope : List ControlContext.Node) (item : Item) :
    Keeps ctx scope (emit item) := keeps_noNodes ctx scope _ (tail_emit _) (nodes_emit _)

theorem keeps_fresh (ctx : Context) (scope : List ControlContext.Node) :
    Keeps ctx scope freshLabel := keeps_noNodes ctx scope _ tail_freshLabel nodes_freshLabel

theorem keeps_lift (ctx : Context) (scope : List ControlContext.Node) (action : LowerM α) :
    Keeps ctx scope (monadLift action) := keeps_noNodes ctx scope _ (tail_lift _) (nodes_lift _)

theorem keeps_forIn (ctx : Context) (scope : List ControlContext.Node)
    (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, Keeps ctx scope (body value acc)) :
    Keeps ctx scope (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact keeps_pure _ _ _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact keeps_bind _ _ _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact keeps_pure _ _ _
      | yield result => exact ih result)

theorem keeps_node (ctx : Context) (scope : List ControlContext.Node)
    (path : List Nat) (source : ControlPoint) (start finish : Label) (exits : Exits)
    (notCall : ∀ destinations name args site, source ≠ .statement (.call destinations name args site)) :
    Keeps ctx scope (addNode ctx path source start finish exits) := by
  intro input value output run good node member
  have same : output = {input with nodes :=
      ⟨ctx.fn.name, path, source, start, finish, exits.returned, exits.broken, exits.continued⟩ :: input.nodes} := by
    cases run
    rfl
  rw [same] at member ⊢
  rcases List.mem_cons.mp member with rfl | old
  · intro destinations name args site recipeCall
    exact False.elim (notCall destinations name args site recipeCall)
  · exact good node old

theorem call_statement_keeps (ctx : Context) (scope : List ControlContext.Node)
    (path : List Nat) (tail : List ControlPoint) (exits : Exits)
    (destinations : List Name) (name : Name) (args : List CallArg) (site : Site)
    (member : (⟨path, .statement (.call destinations name args site), tail⟩ : ControlContext.Node) ∈ scope) :
    Keeps ctx scope (recipeStatement ctx path exits (tail.headD .endFunction)
      (.call destinations name args site)) := by
  intro input value output run good node nodeMember
  cases value
  have allRun := run
  rw [recipeStatement.eq_def] at run
  obtain ⟨start, s1, r1, run⟩ := run_bind_ok run
  obtain ⟨finish, s2, r2, run⟩ := run_bind_ok run
  obtain ⟨u3, s3, r3, run⟩ := run_bind_ok run
  obtain ⟨u4, s4, r4, run⟩ := run_bind_ok run
  obtain ⟨u5, s5, r5, r6⟩ := run_bind_ok run
  cases u3; cases u4; cases u5
  have nodes : output.nodes =
      ⟨ctx.fn.name, path, .statement (.call destinations name args site), start, finish,
        exits.returned, exits.broken, exits.continued⟩ :: input.nodes := by
    have callNodes := nodes_call ctx path (tail.headD .endFunction) destinations name args s4 () s5 r5
    cases r1; cases r2; cases r3; cases r4; cases r6
    exact callNodes
  rw [nodes] at nodeMember
  rcases List.mem_cons.mp nodeMember with root | old
  · subst node
    intro dst callee actuals location callEq
    have same : dst = destinations ∧ callee = name ∧ actuals = args ∧ location = site := by
      cases callEq
      exact ⟨rfl, rfl, rfl, rfl⟩
    rcases same with ⟨rfl, rfl, rfl, rfl⟩
    obtain ⟨isolated, isolatedRun, outputEq⟩ := isolate
      (tail_call ctx path (tail.headD .endFunction) dst callee actuals) r5
    refine ⟨rfl, ⟨path, .statement (.call dst callee actuals location), tail⟩,
      member, rfl, rfl, s4.fresh, isolated, input.items.reverse, [.label finish], isolatedRun, ?_, ?_⟩
    · cases r1; cases r2; cases r3; cases r4; cases r6
      simp only [outputEq, appendTail, List.reverse_cons, List.reverse_append,
        List.nil_append, List.append_assoc, List.cons_append]
    · intro recipeCall member
      cases r6
      rw [outputEq]
      exact List.mem_append_left _ member
  · obtain ⟨isolated, _, same⟩ := isolate
      (tail_statement ctx path exits (tail.headD .endFunction)
        (.call destinations name args site)) allRun
    have extended := Origin.extend ctx scope input.items.reverse input.calls node (good node old)
      [] isolated.items.reverse output.calls
      (by intro recipeCall member; rw [same]; exact List.mem_append_right _ member)
    simpa only [same, appendTail, List.reverse_append, List.nil_append] using extended

#print axioms call_statement_keeps
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
