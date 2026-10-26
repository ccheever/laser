import S4Homes.Recipe.QRet.RowTail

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

def returnBody (ctx : Context) (values : List Expr) (target : Label) : Build Unit := do
  if values.length != ctx.frame.results.length then throw (.invalidProgram "return arity")
  for (value, offset) in values.zip ctx.frame.results do
    recipeExpression ctx 0 value
    slot false 0 ctx.frame offset
  emit (.branch false target)

def HasRet (ctx : Context) (node : SymbolicNode) (items : List Item) : Prop :=
  ∀ values, node.source = .statement (.ret values) →
    node.function = ctx.fn.name ∧ node.returnLabel = returnLabel ctx.fn.name ∧ ∃ fresh output before after,
      (returnBody ctx values node.returnLabel).run {fresh} = .ok ((), output) ∧
      items.reverse = before ++ .label node.startLabel :: output.items.reverse ++ after

theorem HasRet.extend {ctx : Context} {node : SymbolicNode} {items : List Item}
    (h : HasRet ctx node items) (extra : List Item) : HasRet ctx node (extra ++ items) := by
  intro values source
  obtain ⟨function, target, fresh, output, before, after, run, whole⟩ := h values source
  exact ⟨function, target, fresh, output, before, after ++ extra.reverse, run,
    by simp only [List.reverse_append, whole, List.append_assoc, List.cons_append]⟩

def Tracked (ctx : Context) (action : Build α) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    (∃ extra, output.items = extra ++ input.items) ∧
    ∀ node ∈ output.nodes, node ∈ input.nodes ∨ HasRet ctx node output.items

theorem track_pure (value : α) : Tracked ctx (pure value) := by
  intro input result output run
  cases run
  exact ⟨⟨[], rfl⟩, fun node hn => Or.inl hn⟩

theorem track_error (error : CompileError) : Tracked ctx (throw error : Build α) := by
  intro input result output run
  cases run

theorem track_lift (action : LowerM α) : Tracked ctx (monadLift action : Build α) := by
  cases action with
  | error e => intro input result output run; cases run
  | ok value => exact track_pure value

theorem track_bind (action : Build α) (next : α → Build β)
    (ha : Tracked ctx action) (hb : ∀ value, Tracked ctx (next value)) :
    Tracked ctx (action >>= next) := by
  intro input result output run
  obtain ⟨value, middle, first, second⟩ := run_bind_ok run
  obtain ⟨⟨left, hl⟩, hn⟩ := ha input value middle first
  obtain ⟨⟨right, hr⟩, hm⟩ := hb value middle result output second
  refine ⟨⟨right ++ left, by rw [hr, hl, List.append_assoc]⟩, ?_⟩
  intro node member
  rcases hm node member with previous | origin
  · rcases hn node previous with old | origin
    · exact Or.inl old
    · exact Or.inr (hr ▸ origin.extend right)
  · exact Or.inr origin

theorem track_emit (item : Item) : Tracked ctx (emit item) := by
  intro input result output run
  cases run
  exact ⟨⟨[item], rfl⟩, fun node hn => Or.inl hn⟩

theorem track_fresh : Tracked ctx freshLabel := by
  intro input result output run
  cases run
  exact ⟨⟨[], rfl⟩, fun node hn => Or.inl hn⟩

theorem track_addNode (ctx : Context) (path : List Nat) (source : ControlPoint)
    (start finish : Label) (exits : Exits)
    (nonret : ∀ values, source ≠ .statement (.ret values)) :
    Tracked ctx (addNode ctx path source start finish exits) := by
  intro input result output run
  cases run
  refine ⟨⟨[], rfl⟩, ?_⟩
  intro node member
  rcases List.mem_cons.mp member with rfl | old
  · exact Or.inr (fun values source => False.elim (nonret values source))
  · exact Or.inl old

theorem track_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : Tracked ctx yes) (hn : Tracked ctx no) : Tracked ctx (if condition then yes else no) := by
  split <;> assumption

theorem track_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, Tracked ctx (body value acc)) : Tracked ctx (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact track_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact track_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact track_pure _
      | yield result => exact ih result)

attribute [local irreducible] Tracked

theorem track_constant (dst : Arm64.Reg) (value : Addr) : Tracked ctx (constant dst value) := by
  unfold constant
  apply track_bind _ _ (track_emit _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply track_bind
  · apply track_forIn
    intro k acc
    split
    · exact track_bind _ _ (track_emit _) (fun _ => track_pure _)
    · exact track_pure _
  · intro _; exact track_pure _

theorem track_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg)
    (offset : Nat) : Tracked ctx (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact track_emit _
  · exact track_bind _ _ (track_constant _ _) (fun _ =>
      track_bind _ _ (track_emit _) (fun _ => track_emit _))

theorem track_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    Tracked ctx (slot load r frame offset) := track_memoryAt _ _ _ _ _

theorem track_normalize (r : Arm64.Reg) (ty : Ty) : Tracked ctx (normalize r ty) := by
  unfold normalize
  split
  · exact track_emit _
  · exact track_pure _

theorem track_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    Tracked ctx (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact track_emit _
  · exact track_pure _

theorem track_readHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tracked ctx (readHome options frame home dst) := by
  unfold readHome
  repeat' first
    | exact track_pure _
    | exact track_emit _
    | exact track_lift _
    | exact track_slot _ _ _ _
    | exact track_memoryAt _ _ _ _ _
    | refine track_bind _ _ ?_ (fun value => ?_)
    | apply track_if
    | split

theorem track_writeHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    Tracked ctx (writeHome options frame home src) := by
  unfold writeHome
  repeat' first
    | exact track_pure _
    | exact track_emit _
    | exact track_lift _
    | exact track_slot _ _ _ _
    | exact track_memoryAt _ _ _ _ _
    | refine track_bind _ _ ?_ (fun value => ?_)
    | apply track_if
    | split

theorem track_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    Tracked ctx (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  dsimp only
  split
  · unfold Tracked; intro input value output run; cases run
  · split
    · split
      · exact track_constant _ _
      · exact track_emit _
    · exact track_bind _ _ (track_lift _) (fun _ => track_slot _ _ _ _)


theorem track_operand (ctx : Context) (depth : Nat) (rhs : Expr) (fallback : Build Unit)
    (good : Tracked ctx fallback) : Tracked ctx (operandAction ctx depth rhs fallback) := by
  cases rhs
  all_goals try (cases ‹Value›)
  all_goals simp only [operandAction]
  all_goals repeat' first
    | assumption
    | exact track_pure _
    | exact track_emit _
    | exact track_lift _
    | exact track_constant _ _
    | exact track_normalize _ _
    | exact track_signedExtend _ _ _
    | exact track_slot _ _ _ _
    | exact track_readHome _ _ _ _
    | exact track_bufferPart _ _ _ _
    | refine track_bind _ _ ?_ (fun value => ?_)
    | split
    | (unfold Tracked; intro input value output run; cases run)

theorem track_binary (traceCtx : Context) (ty : Ty) (op : BinOp) (sign : Signedness) :
    Tracked traceCtx (R3.ExpressionProof.binaryAction ty op sign) := by
  cases op <;> simp only [R3.ExpressionProof.binaryAction]
  all_goals repeat' first
    | assumption
    | exact track_pure _
    | exact track_emit _
    | exact track_lift _
    | exact track_constant _ _
    | exact track_normalize _ _
    | exact track_signedExtend _ _ _
    | exact track_slot _ _ _ _
    | exact track_readHome _ _ _ _
    | exact track_bufferPart _ _ _ _
    | refine track_bind _ _ ?_ (fun value => ?_)
    | split
    | (unfold Tracked; intro input value output run; cases run)

attribute [local irreducible] recipeExpression

theorem track_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    Tracked ctx (recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · unfold Tracked; intro input value output run; cases run
    · exact track_bind _ _ (track_lift _) (fun _ => track_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact track_constant _ _ | (unfold Tracked; intro input value output run; cases run)
  | len buffer =>
    rw [recipeExpression]
    split
    · unfold Tracked; intro input value output run; cases run
    · exact track_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := track_expression ctx (depth+1) arg
    rw [recipeExpression]
    split
    · unfold Tracked; intro input value output run; cases run
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact track_pure _
        | exact track_emit _
        | exact track_lift _
        | exact track_normalize _ _
        | exact track_signedExtend _ _ _
        | (refine track_bind _ _ ?_ (fun value => ?_))
        | apply track_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := track_expression ctx (depth+1) lhs
    have hb := track_expression ctx (depth+1) rhs
    rw [binary_recipe]
    repeat' first
    | assumption
    | exact track_operand _ _ _ _ hb
    | exact track_binary _ _ _ _
    | exact track_pure _
    | exact track_lift _
    | refine track_bind _ _ ?_ (fun value => ?_)
    | split
    | (unfold Tracked; intro input value output run; cases run)
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := track_expression ctx (depth+1) lhs
    all_goals have hb := track_expression ctx (depth+1) rhs
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (unfold Tracked; intro input value output run; cases run)
    all_goals (repeat' (first
      | assumption
      | exact track_pure _
      | exact track_emit _
      | exact track_fresh
      | (refine track_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := track_expression ctx (depth+1) arg
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (unfold Tracked; intro input value output run; cases run)
    all_goals (repeat' (first
      | assumption
      | exact track_pure _
      | exact track_emit _
      | exact track_lift _
      | exact track_constant _ _
      | exact track_normalize _ _
      | exact track_signedExtend _ _ _
      | exact track_fresh
      | (refine track_bind _ _ ?_ (fun value => ?_))
      | apply track_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (unfold Tracked; intro input value output run; cases run)
termination_by structural expr

theorem track_spill (frame : FunctionFrame) (load : Bool) : Tracked ctx (spill frame load) := by
  unfold spill
  apply track_bind
  · apply track_forIn
    intro home acc
    split
    · exact track_bind _ _ (track_slot _ _ _ _) (fun _ => track_pure _)
    · exact track_pure _
  · intro _; exact track_pure _

theorem track_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tracked ctx (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact track_slot _ _ _ _
  · exact track_bind _ _ (track_constant _ _) (fun _ => track_emit _)

theorem track_prepareArgument (ctx : Context) (callee : FunctionFrame)
    (param : Param) (arg : CallArg) : Tracked ctx (recipePrepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> simp only [recipePrepareArgument]
  all_goals (repeat' (first
    | exact track_pure _
    | exact track_emit _
    | exact track_lift _
    | exact track_expression _ _ _
    | exact track_slot _ _ _ _
    | exact track_bufferPart _ _ _ _
    | exact track_homePointer _ _ _
    | apply track_forIn
    | apply track_bind
    | (intro value)
    | split
    | (unfold Tracked; intro input value output run; cases run)))



end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
