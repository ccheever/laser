import S4Homes.Recipe.QRet.ReturnTrace

/-!
[observed] S3 return-node tracing over the actual configured writer.
-- @ref LLP 0002.003#118-s4-the-route — recover configured return origins without a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc RowSyntax
open Encode (Item Label)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

attribute [local irreducible] Tracked

theorem tail_returnBody (ctx : Context) (values : List Expr) (target : Label) :
    Tail (returnBody ctx values target) := by
  unfold returnBody
  dsimp only
  split
  · intro head tail; rfl
  · refine tail_bind _ _ ?_ (fun _ => tail_emit _)
    apply tail_forIn
    intro pair acc
    exact tail_bind _ _ (tail_expression _ _ _) (fun _ =>
      tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_pure _))

theorem track_returnBody (ctx : Context) (values : List Expr) (target : Label) :
    Tracked ctx (returnBody ctx values target) := by
  unfold returnBody
  dsimp only
  split
  · unfold Tracked; intro input value output run; cases run
  · refine track_bind _ _ ?_ (fun _ => track_emit _)
    apply track_forIn
    intro pair acc
    exact track_bind _ _ (track_expression _ _ _) (fun _ =>
      track_bind _ _ (track_slot _ _ _ _) (fun _ => track_pure _))

theorem track_return (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (values : List Expr)
    (returned : exits.returned = returnLabel ctx.fn.name) :
    Tracked ctx (recipeStatement ctx path exits continuation (.ret values)) := by
  unfold Tracked
  intro input value output run
  let start := "L" ++ toString input.fresh
  let finish := "L" ++ toString (input.fresh + 1)
  let node : SymbolicNode := ⟨ctx.fn.name, path, .statement (.ret values), start, finish,
    exits.returned, exits.broken, exits.continued⟩
  let head : BuildState := { input with
    items := .label start :: input.items
    nodes := node :: input.nodes
    fresh := input.fresh + 2 }
  rw [recipeStatement.eq_def] at run
  obtain ⟨actualStart, s1, first, run⟩ := run_bind_ok run
  have startEq : (start, {input with fresh := input.fresh + 1}) = (actualStart, s1) := Except.ok.inj first
  rcases Prod.mk.inj startEq with ⟨rfl, rfl⟩
  obtain ⟨actualFinish, s2, second, run⟩ := run_bind_ok run
  have finishEq : (finish, {input with fresh := input.fresh + 2}) = (actualFinish, s2) := Except.ok.inj second
  rcases Prod.mk.inj finishEq with ⟨rfl, rfl⟩
  obtain ⟨u, s3, marked, run⟩ := run_bind_ok run
  cases u
  have markEq : s3 = {input with fresh := input.fresh + 2, items := .label start :: input.items} :=
    (congrArg Prod.snd (Except.ok.inj marked)).symm
  subst s3
  obtain ⟨u, s4, added, run⟩ := run_bind_ok run
  cases u
  have headEq : s4 = head := (congrArg Prod.snd (Except.ok.inj added)).symm
  subst s4
  dsimp only at run
  cases arity : (values.length != ctx.frame.results.length) with
  | true => simp only [arity, ite_true] at run; cases run
  | false =>
    simp only [arity, Bool.false_eq_true, ite_false] at run
    obtain ⟨u, loopState, loopRun, branchTail⟩ := run_bind_ok run
    cases u
    obtain ⟨u, middle, branchRun, finishRun⟩ := run_bind_ok branchTail
    cases u
    have bodyRun : (returnBody ctx values exits.returned).run head = .ok ((), middle) := by
      simp only [returnBody, arity, Bool.false_eq_true, ite_false]
      rw [StateT.run_bind, loopRun]
      exact branchRun
    have eq : ((), {middle with items := .label finish :: middle.items}) = (value, output) :=
      Except.ok.inj finishRun
    have out : output = {middle with items := .label finish :: middle.items} := (congrArg Prod.snd eq).symm
    subst output
    obtain ⟨isolated, isolatedRun, middleEq⟩ := isolate (tail_returnBody ctx values exits.returned) bodyRun
    have tracking := track_returnBody ctx values exits.returned
    unfold Tracked at tracking
    obtain ⟨⟨extra, items⟩, nodes⟩ := tracking head () middle bodyRun
    refine ⟨⟨.label finish :: extra ++ [.label start], ?_⟩, ?_⟩
    · simp only [items, head, List.cons_append, List.append_assoc, List.singleton_append, List.nil_append]
    · intro found member
      rcases nodes found member with old | origin
      · rcases List.mem_cons.mp old with same | previous
        · subst found
          apply Or.inr
          intro es source
          have same : es = values := by cases source; rfl
          subst es
          refine ⟨rfl, returned, head.fresh, isolated, input.items.reverse, [.label finish], isolatedRun, ?_⟩
          simp only [middleEq, appendTail, head, List.reverse_cons, List.reverse_append,
            List.append_assoc, List.cons_append, List.nil_append, node]
        · exact Or.inl previous
      · exact Or.inr (origin.extend [.label finish])

theorem track_addCall (site : SymbolicCall) :
    Tracked ctx (modify fun s => {s with calls := site :: s.calls} : Build Unit) := by
  unfold Tracked
  intro input result output run
  cases run
  exact ⟨⟨[], rfl⟩, fun node hn => Or.inl hn⟩

theorem track_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) :
    Tracked ctx (recipeCall ctx path continuation dst name args) := by
  unfold recipeCall
  repeat' first
    | exact track_pure _
    | exact track_emit _
    | exact track_lift _
    | exact track_spill _ _
    | exact track_prepareArgument _ _ _ _
    | exact track_slot _ _ _ _
    | exact track_writeHome _ _ _ _
    | exact track_fresh
    | exact track_addCall _
    | exact track_error _
    | apply track_forIn
    | apply track_bind
    | (intro value)
    | split
    | (unfold Tracked; intro input result output run; cases run)

theorem track_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    Tracked ctx (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  refine track_bind _ _ (track_constant _ _) (fun _ => ?_)
  refine track_bind _ _ (track_emit _) (fun _ => ?_)
  refine track_bind _ _ (track_bufferPart _ _ _ _) (fun _ => ?_)
  refine track_bind _ _ (track_emit _) (fun _ => ?_)
  split
  · exact track_bind _ _ (track_constant _ _) (fun _ => track_emit _)
  · exact track_pure _

theorem track_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt)
    (returned : exits.returned = returnLabel ctx.fn.name) :
    Tracked ctx (recipeStatement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  case ret values => exact track_return ctx path exits continuation values returned
  case seq first second firstIH secondIH =>
    rw [recipeStatement.eq_def]
    refine track_bind _ _ track_fresh (fun start => ?_)
    refine track_bind _ _ track_fresh (fun finish => ?_)
    refine track_bind _ _ (track_emit _) (fun _ => ?_)
    refine track_bind _ _ (track_addNode _ _ _ _ _ _ (by intro values h; cases h)) (fun _ => ?_)
    dsimp only
    refine track_bind _ _ (firstIH _ _ _ returned) (fun _ => ?_)
    exact track_bind _ _ (secondIH _ _ _ returned) (fun _ => track_emit _)
  case ite prep condition yes no prepIH yesIH noIH =>
    rw [recipeStatement.eq_def]
    refine track_bind _ _ track_fresh (fun start => ?_)
    refine track_bind _ _ track_fresh (fun finish => ?_)
    refine track_bind _ _ (track_emit _) (fun _ => ?_)
    refine track_bind _ _ (track_addNode _ _ _ _ _ _ (by intro values h; cases h)) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact prepIH _ _ _ returned
      | exact yesIH _ _ _ returned
      | exact noIH _ _ _ returned
      | exact track_emit _
      | exact track_fresh
      | exact track_addNode _ _ _ _ _ _ (by intro values h; cases h)
      | exact track_expression _ _ _
      | refine track_bind _ _ ?_ (fun value => ?_)
  case «while» prep condition annotation body prepIH bodyIH =>
    rw [recipeStatement.eq_def]
    refine track_bind _ _ track_fresh (fun start => ?_)
    refine track_bind _ _ track_fresh (fun finish => ?_)
    refine track_bind _ _ (track_emit _) (fun _ => ?_)
    refine track_bind _ _ (track_addNode _ _ _ _ _ _ (by intro values h; cases h)) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact prepIH _ _ _ returned
      | exact bodyIH _ _ _ returned
      | exact track_emit _
      | exact track_fresh
      | exact track_addNode _ _ _ _ _ _ (by intro values h; cases h)
      | exact track_expression _ _ _
      | refine track_bind _ _ ?_ (fun value => ?_)
  all_goals
    rw [recipeStatement.eq_def]
    refine track_bind _ _ track_fresh (fun start => ?_)
    refine track_bind _ _ track_fresh (fun finish => ?_)
    refine track_bind _ _ (track_emit _) (fun _ => ?_)
    refine track_bind _ _ (track_addNode _ _ _ _ _ _ (by intro values h; cases h)) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact track_pure _
      | exact track_emit _
      | exact track_lift _
      | exact track_error _
      | exact track_expression _ _ _
      | exact track_slot _ _ _ _
      | exact track_call _ _ _ _ _ _
      | exact track_writeHome _ _ _ _
      | exact track_fieldAddress _ _ _ _
      | exact track_memoryAt _ _ _ _ _
      | exact track_fresh
      | exact track_addNode _ _ _ _ _ _ (by intro values h; cases h)
      | refine track_forIn _ _ _ (fun value acc => ?_)
      | refine track_bind _ _ ?_ (fun value => ?_)
      | split



#print axioms track_statement
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
