import S4Homes.Recipe.R4.NodeFree

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxReturnTrace.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ReturnRun (ctx : S4Homes.Context) (node : SymbolicNode) (es : List Expr) (items : List Item) : Prop :=
  ∃ s t path exits continuation,
    node = ⟨ctx.fn.name,path,.statement (.ret es),"L"++toString s.fresh,
      "L"++toString (s.fresh+1),exits.returned,exits.broken,exits.continued⟩ ∧
    exits.returned = returnLabel ctx.fn.name ∧
    (recipeStatement ctx path exits continuation (.ret es)).run s = .ok ((),t) ∧
    t.items.reverse.IsInfix items

def AllReturns (good : Context → Prop) (s : BuildState) : Prop :=
  ∀ node ∈ s.nodes, ∀ es, node.source = .statement (.ret es) →
    ∃ ctx, good ctx ∧ ReturnRun ctx node es s.items.reverse

def Tracks (good : Context → Prop) (action : Build α) : Prop :=
  ∀ s value t, action.run s = .ok (value,t) → AllReturns good s → AllReturns good t

theorem allReturns_extend (good : Context → Prop) (s t : BuildState) (hg : Extends s t)
    (hs : AllReturns good s) (node : SymbolicNode) (hn : node ∈ s.nodes) (es : List Expr)
    (he : node.source = .statement (.ret es)) :
    ∃ ctx, good ctx ∧ ReturnRun ctx node es t.items.reverse := by
  obtain ⟨ctx,hctx,before,after,path,exits,cont,hnode,hreturned,hr,hprefix⟩ := hs node hn es he
  refine ⟨ctx,hctx,before,after,path,exits,cont,hnode,hreturned,hr,hprefix.trans ?_⟩
  obtain ⟨suffix_,hh⟩ := hg.items
  exact ⟨[],suffix_.reverse,by simp only [← hh,List.reverse_append,List.nil_append]⟩

theorem tracks_nodeFree (good : Context → Prop) (action : Build α)
    (hg : Growing action) (hn : NodeFree action) : Tracks good action := by
  intro s value t hr hs node hm es he
  apply allReturns_extend good s t (hg s value t hr) hs node _ es he
  simpa only [hn s value t hr] using hm

theorem tracks_bind (good : Context → Prop) (action : Build α) (next : α → Build β)
    (ha : Tracks good action) (hn : ∀ value, Tracks good (next value)) : Tracks good (action >>= next) := by
  intro s value t hr hs
  obtain ⟨v,middle,hm,ht⟩ := bind_run_success action next s t value hr
  exact hn v middle value t ht (ha s v middle hm hs)

theorem tracks_forIn (good : Context → Prop) (xs : List α) (init : β)
    (f : α → β → Build (ForInStep β)) (hf : ∀ a b, Tracks good (f a b)) :
    Tracks good (forIn xs init f) := by
  induction xs generalizing init with
  | nil => exact tracks_nodeFree _ _ (growing_pure _) (nodeFree_pure _)
  | cons a xs ih =>
    rw [List.forIn_cons]
    apply tracks_bind _ _ _ (hf a init)
    intro step
    cases step with
    | done value => exact tracks_nodeFree _ _ (growing_pure _) (nodeFree_pure _)
    | yield value => exact ih value

theorem tracks_addNode (good : Context → Prop) (ctx : S4Homes.Context) (path : List Nat)
    (source : ControlPoint) (start finish : Label) (exits : Exits)
    (hn : ∀ es, source ≠ .statement (.ret es)) :
    Tracks good (addNode ctx path source start finish exits) := by
  intro s value t hr hs
  have he : ((),{s with nodes := ⟨ctx.fn.name,path,source,start,finish,
    exits.returned,exits.broken,exits.continued⟩::s.nodes}) = (value,t) := Except.ok.inj hr
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj he
  intro node hm es he
  rcases List.mem_cons.mp hm with rfl | hm
  · exact False.elim (hn es he)
  · exact hs node hm es he

def returnBody (ctx : S4Homes.Context) (exits : Exits) (finish : Label) (es : List Expr) : Build Unit := do
  if es.length != ctx.frame.results.length then throw (.invalidProgram "return arity")
  for (value,offset) in es.zip ctx.frame.results do
    recipeExpression ctx 0 value
    slot false 0 ctx.frame offset
  emit (.branch false exits.returned)
  mark finish

attribute [local irreducible] Growing NodeFree StateT.bind StateT.pure StateT.lift recipeExpression recipeStatement

theorem nodeFree_returnBody (ctx : S4Homes.Context) (exits : Exits) (finish : Label) (es : List Expr) :
    NodeFree (returnBody ctx exits finish es) := by
  unfold returnBody
  repeat' first
    | exact nodeFree_pure _
    | exact nodeFree_expression _ _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_emit _
    | exact nodeFree_mark _
    | exact nodeFree_throw _
    | apply nodeFree_forIn
    | apply nodeFree_bind
    | (intro)
    | split

attribute [local semireducible] Growing NodeFree StateT.bind StateT.pure StateT.lift recipeExpression recipeStatement

theorem tracks_return (good : Context → Prop) (ctx : S4Homes.Context) (hctx : good ctx)
    (path : List Nat) (exits : Exits) (hreturned : exits.returned = returnLabel ctx.fn.name)
    (continuation : ControlPoint) (es : List Expr) :
    Tracks good (recipeStatement ctx path exits continuation (.ret es)) := by
  intro s value t hr hs
  cases value
  have hb : (returnBody ctx exits ("L"++toString (s.fresh+1)) es).run
      (markedStatement ctx path exits (.ret es) s) = .ok ((),t) := by
    rw [recipeStatement.eq_def] at hr
    exact hr
  have hn := nodeFree_returnBody ctx exits ("L"++toString (s.fresh+1)) es _ () t hb
  intro node hm actual he
  rw [hn] at hm
  rcases List.mem_cons.mp hm with hnode | hm
  · have hsource : es = actual := by
      rw [hnode] at he
      exact Stmt.ret.inj (ControlPoint.statement.inj he)
    subst actual
    exact ⟨ctx,hctx,s,t,path,exits,continuation,hnode,hreturned,hr,⟨[],[],by simp⟩⟩
  · exact allReturns_extend good s t (growing_statement _ _ _ _ _ s () t hr) hs node hm actual he

attribute [local irreducible] Growing NodeFree Tracks StateT.bind StateT.pure StateT.lift recipeExpression recipeStatement

set_option maxHeartbeats 1000000 in
theorem tracks_statement (good : Context → Prop) (ctx : S4Homes.Context) (hctx : good ctx)
    (path : List Nat) (exits : Exits) (hreturned : exits.returned = returnLabel ctx.fn.name)
    (continuation : ControlPoint) (stmt : Stmt) :
    Tracks good (recipeStatement ctx path exits continuation stmt) := by
  cases stmt
  case ret es => exact tracks_return good ctx hctx path exits hreturned continuation es
  case' seq first second =>
    have firstTrack (path : List Nat) (exits : Exits) (hret : exits.returned = returnLabel ctx.fn.name)
        (continuation : ControlPoint) :=
      tracks_statement good ctx hctx path exits hret continuation first
    have secondTrack (path : List Nat) (exits : Exits) (hret : exits.returned = returnLabel ctx.fn.name)
        (continuation : ControlPoint) :=
      tracks_statement good ctx hctx path exits hret continuation second
  case' ite prep condition yes no =>
    have prepTrack (path : List Nat) (exits : Exits) (hret : exits.returned = returnLabel ctx.fn.name)
        (continuation : ControlPoint) :=
      tracks_statement good ctx hctx path exits hret continuation prep
    have yesTrack (path : List Nat) (exits : Exits) (hret : exits.returned = returnLabel ctx.fn.name)
        (continuation : ControlPoint) :=
      tracks_statement good ctx hctx path exits hret continuation yes
    have noTrack (path : List Nat) (exits : Exits) (hret : exits.returned = returnLabel ctx.fn.name)
        (continuation : ControlPoint) :=
      tracks_statement good ctx hctx path exits hret continuation no
  case' «while» prep condition ann body =>
    have prepTrack (path : List Nat) (exits : Exits) (hret : exits.returned = returnLabel ctx.fn.name)
        (continuation : ControlPoint) :=
      tracks_statement good ctx hctx path exits hret continuation prep
    have bodyTrack (path : List Nat) (exits : Exits) (hret : exits.returned = returnLabel ctx.fn.name)
        (continuation : ControlPoint) :=
      tracks_statement good ctx hctx path exits hret continuation body
  all_goals rewrite [recipeStatement.eq_def]
  all_goals try { dsimp only }
  all_goals repeat' first
    | contradiction
    | (apply firstTrack; exact hreturned)
    | (apply secondTrack; exact hreturned)
    | (apply prepTrack; exact hreturned)
    | (apply yesTrack; exact hreturned)
    | (apply noTrack; exact hreturned)
    | (apply bodyTrack; exact hreturned)
    | exact tracks_nodeFree _ _ (growing_pure _) (nodeFree_pure _)
    | exact tracks_nodeFree _ _ (growing_ins _) (nodeFree_ins _)
    | exact tracks_nodeFree _ _ (growing_emit _) (nodeFree_emit _)
    | exact tracks_nodeFree _ _ growing_fresh nodeFree_fresh
    | exact tracks_nodeFree _ _ (growing_mark _) (nodeFree_mark _)
    | exact tracks_nodeFree _ _ (growing_expression _ _ _) (nodeFree_expression _ _ _)
    | exact tracks_nodeFree _ _ (growing_call _ _ _ _ _ _) (nodeFree_call _ _ _ _ _ _)
    | exact tracks_nodeFree _ _ (growing_fieldAddress _ _ _ _) (nodeFree_fieldAddress _ _ _ _)
    | exact tracks_nodeFree _ _ (growing_memoryAt _ _ _ _ _) (nodeFree_memoryAt _ _ _ _ _)
    | exact tracks_nodeFree _ _ (growing_slot _ _ _ _) (nodeFree_slot _ _ _ _)
    | exact tracks_nodeFree _ _ (growing_writeHome _ _ _ _) (nodeFree_writeHome _ _ _ _)
    | exact tracks_nodeFree _ _ (growing_throw _) (nodeFree_throw _)
    | exact tracks_nodeFree _ _ (growing_lift _) (nodeFree_lift _)
    | apply tracks_addNode; (intro es he; cases he)
    | apply tracks_forIn
    | apply tracks_bind
    | (intro)
    | split
termination_by structural stmt

#print axioms tracks_statement
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
