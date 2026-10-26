import S4Homes.Recipe.QRet.Contracts

/-!
[observed] Adapted from S3 Frames/ImplicitReturn/NodeLabels.lean. Builder
invariants are independent of memory widths and whether undefined homes are
zeroed; the only changed leaves account for option-controlled home recipes.
-- @ref LLP 0002.003#118-s4-the-route — keep end labels after removing the zero prefix.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item)
set_option backward.isDefEq.respectTransparency true

/-- Every end node starts at its own function's return label. -/
def EndLabels (state : BuildState) : Prop :=
  ∀ node ∈ state.nodes, node.source = .endFunction →
    node.startLabel = returnLabel node.function

/-- A builder action preserves the end-label invariant on existing metadata. -/
def KeepsEnd (action : Build α) : Prop :=
  ∀ input output value, action.run input = .ok (value, output) →
    EndLabels input → EndLabels output

theorem keep_pure (value : α) : KeepsEnd (pure value) := by
  intro input output result run good
  cases run
  exact good

theorem keep_lift (action : LowerM α) : KeepsEnd (monadLift action) := by
  unfold KeepsEnd
  intro input output value run good
  cases action with
  | error e => cases run
  | ok result => cases run; exact good

theorem keep_bind (action : Build α) (next : α → Build β)
    (ha : KeepsEnd action) (hb : ∀ value, KeepsEnd (next value)) :
    KeepsEnd (action >>= next) := by
  unfold KeepsEnd
  intro input output value run good
  obtain ⟨result, middle, first, second⟩ := run_bind_ok run
  exact hb result middle output value second (ha input middle result first good)

theorem keep_emit (item : Item) : KeepsEnd (emit item) := by
  unfold KeepsEnd
  intro input output value run good
  cases run
  exact good

theorem keep_freshLabel : KeepsEnd freshLabel := by
  unfold KeepsEnd
  intro input output value run good
  cases run
  exact good

theorem keep_addNode (ctx : Context) (path : List Nat) (source : ControlPoint)
    (startLabel endLabel : String) (exits : Exits)
    (valid : source = .endFunction → startLabel = returnLabel ctx.fn.name) :
    KeepsEnd (addNode ctx path source startLabel endLabel exits) := by
  unfold KeepsEnd
  intro input output value run good
  cases run
  intro node member ended
  rcases List.mem_cons.mp member with rfl | previous
  · exact valid ended
  · exact good node previous ended

attribute [local irreducible] KeepsEnd

theorem keep_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : KeepsEnd yes) (hn : KeepsEnd no) : KeepsEnd (if condition then yes else no) := by
  split <;> assumption

theorem keep_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, KeepsEnd (body value acc)) : KeepsEnd (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact keep_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact keep_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact keep_pure _
      | yield result => exact ih result)

theorem keep_constant (dst : Arm64.Reg) (value : Addr) : KeepsEnd (constant dst value) := by
  unfold constant
  apply keep_bind _ _ (keep_emit _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply keep_bind
  · apply keep_forIn
    intro k acc
    split
    · exact keep_bind _ _ (keep_emit _) (fun _ => keep_pure _)
    · exact keep_pure _
  · intro _; exact keep_pure _

theorem keep_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg)
    (offset : Nat) : KeepsEnd (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact keep_emit _
  · exact keep_bind _ _ (keep_constant _ _) (fun _ =>
      keep_bind _ _ (keep_emit _) (fun _ => keep_emit _))

theorem keep_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    KeepsEnd (slot load r frame offset) := keep_memoryAt _ _ _ _ _

theorem keep_normalize (r : Arm64.Reg) (ty : Ty) : KeepsEnd (normalize r ty) := by
  unfold normalize
  split
  · exact keep_emit _
  · exact keep_pure _

theorem keep_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    KeepsEnd (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact keep_emit _
  · exact keep_pure _

theorem keep_readHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    KeepsEnd (readHome options frame home dst) := by
  unfold readHome
  repeat' first
    | exact keep_pure _
    | exact keep_emit _
    | exact keep_lift _
    | exact keep_slot _ _ _ _
    | exact keep_memoryAt _ _ _ _ _
    | refine keep_bind _ _ ?_ (fun value => ?_)
    | apply keep_if
    | split

theorem keep_writeHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    KeepsEnd (writeHome options frame home src) := by
  unfold writeHome
  repeat' first
    | exact keep_pure _
    | exact keep_emit _
    | exact keep_lift _
    | exact keep_slot _ _ _ _
    | exact keep_memoryAt _ _ _ _ _
    | refine keep_bind _ _ ?_ (fun value => ?_)
    | apply keep_if
    | split

theorem keep_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    KeepsEnd (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  dsimp only
  split
  · unfold KeepsEnd; intro input output value run good; cases run <;> exact good
  · split
    · split
      · exact keep_constant _ _
      · exact keep_emit _
    · exact keep_bind _ _ (keep_lift _) (fun _ => keep_slot _ _ _ _)

set_option maxHeartbeats 2000000
theorem keep_operand (ctx : Context) (depth : Nat) (rhs : Expr) (fallback : Build Unit)
    (good : KeepsEnd fallback) : KeepsEnd (operandAction ctx depth rhs fallback) := by
  cases rhs
  all_goals try (cases ‹Value›)
  all_goals simp only [operandAction]
  all_goals repeat' first
    | assumption
    | exact keep_pure _
    | exact keep_emit _
    | exact keep_lift _
    | exact keep_constant _ _
    | exact keep_normalize _ _
    | exact keep_signedExtend _ _ _
    | exact keep_slot _ _ _ _
    | exact keep_readHome _ _ _ _
    | exact keep_bufferPart _ _ _ _
    | refine keep_bind _ _ ?_ (fun value => ?_)
    | split
    | (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)

theorem keep_binary (ty : Ty) (op : BinOp) (sign : Signedness) :
    KeepsEnd (R3.ExpressionProof.binaryAction ty op sign) := by
  cases op <;> simp only [R3.ExpressionProof.binaryAction]
  all_goals repeat' first
    | assumption
    | exact keep_pure _
    | exact keep_emit _
    | exact keep_lift _
    | exact keep_constant _ _
    | exact keep_normalize _ _
    | exact keep_signedExtend _ _ _
    | exact keep_slot _ _ _ _
    | exact keep_readHome _ _ _ _
    | exact keep_bufferPart _ _ _ _
    | refine keep_bind _ _ ?_ (fun value => ?_)
    | split
    | (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)

attribute [local irreducible] recipeExpression

theorem keep_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    KeepsEnd (recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · unfold KeepsEnd; intro input output value run good; cases run <;> exact good
    · exact keep_bind _ _ (keep_lift _) (fun _ => keep_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact keep_constant _ _ | (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)
  | len buffer =>
    rw [recipeExpression]
    split
    · unfold KeepsEnd; intro input output value run good; cases run <;> exact good
    · exact keep_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := keep_expression ctx (depth+1) arg
    rw [recipeExpression]
    split
    · unfold KeepsEnd; intro input output value run good; cases run <;> exact good
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact keep_pure _
        | exact keep_emit _
        | exact keep_lift _
        | exact keep_normalize _ _
        | exact keep_signedExtend _ _ _
        | (refine keep_bind _ _ ?_ (fun value => ?_))
        | apply keep_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := keep_expression ctx (depth+1) lhs
    have hb := keep_expression ctx (depth+1) rhs
    rw [binary_recipe]
    repeat' first
    | assumption
    | exact keep_operand _ _ _ _ hb
    | exact keep_binary _ _ _
    | exact keep_pure _
    | exact keep_lift _
    | refine keep_bind _ _ ?_ (fun value => ?_)
    | split
    | (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := keep_expression ctx (depth+1) lhs
    all_goals have hb := keep_expression ctx (depth+1) rhs
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)
    all_goals (repeat' (first
      | assumption
      | exact keep_pure _
      | exact keep_emit _
      | exact keep_freshLabel
      | (refine keep_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := keep_expression ctx (depth+1) arg
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)
    all_goals (repeat' (first
      | assumption
      | exact keep_pure _
      | exact keep_emit _
      | exact keep_lift _
      | exact keep_constant _ _
      | exact keep_normalize _ _
      | exact keep_signedExtend _ _ _
      | exact keep_freshLabel
      | (refine keep_bind _ _ ?_ (fun value => ?_))
      | apply keep_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)
termination_by structural expr

theorem keep_spill (frame : FunctionFrame) (load : Bool) : KeepsEnd (spill frame load) := by
  unfold spill
  apply keep_bind
  · apply keep_forIn
    intro home acc
    split
    · exact keep_bind _ _ (keep_slot _ _ _ _) (fun _ => keep_pure _)
    · exact keep_pure _
  · intro _; exact keep_pure _

theorem keep_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    KeepsEnd (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact keep_slot _ _ _ _
  · exact keep_bind _ _ (keep_constant _ _) (fun _ => keep_emit _)

theorem keep_prepareArgument (ctx : Context) (callee : FunctionFrame)
    (param : Param) (arg : CallArg) : KeepsEnd (recipePrepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> simp only [recipePrepareArgument]
  all_goals (repeat' (first
    | exact keep_pure _
    | exact keep_emit _
    | exact keep_lift _
    | exact keep_expression _ _ _
    | exact keep_slot _ _ _ _
    | exact keep_bufferPart _ _ _ _
    | exact keep_homePointer _ _ _
    | apply keep_forIn
    | apply keep_bind
    | (intro value)
    | split
    | (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)))

theorem keep_addCall (site : SymbolicCall) :
    KeepsEnd (modify fun s => {s with calls := site :: s.calls} : Build Unit) := by
  unfold KeepsEnd
  intro input output value run good
  cases run
  exact good

theorem keep_error (error : CompileError) : KeepsEnd (throw error : Build α) := by
  unfold KeepsEnd
  intro input output value run good
  cases run

theorem keep_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) :
    KeepsEnd (recipeCall ctx path continuation dst name args) := by
  unfold recipeCall
  repeat' first
    | exact keep_pure _
    | exact keep_emit _
    | exact keep_lift _
    | exact keep_spill _ _
    | exact keep_prepareArgument _ _ _ _
    | exact keep_slot _ _ _ _
    | exact keep_writeHome _ _ _ _
    | exact keep_freshLabel
    | exact keep_addCall _
    | exact keep_error _
    | apply keep_forIn
    | apply keep_bind
    | (intro value)
    | split
    | (unfold KeepsEnd; intro input output value run good; cases run <;> exact good)

theorem keep_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    KeepsEnd (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  refine keep_bind _ _ (keep_constant _ _) (fun _ => ?_)
  refine keep_bind _ _ (keep_emit _) (fun _ => ?_)
  refine keep_bind _ _ (keep_bufferPart _ _ _ _) (fun _ => ?_)
  refine keep_bind _ _ (keep_emit _) (fun _ => ?_)
  split
  · exact keep_bind _ _ (keep_constant _ _) (fun _ => keep_emit _)
  · exact keep_pure _

theorem keep_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    KeepsEnd (recipeStatement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  case seq first second firstIH secondIH =>
    rw [recipeStatement.eq_def]
    refine keep_bind _ _ keep_freshLabel (fun start => ?_)
    refine keep_bind _ _ keep_freshLabel (fun finish => ?_)
    refine keep_bind _ _ (keep_emit _) (fun _ => ?_)
    refine keep_bind _ _ (keep_addNode _ _ _ _ _ _ (by simp)) (fun _ => ?_)
    dsimp only
    refine keep_bind _ _ (firstIH _ _ _) (fun _ => ?_)
    exact keep_bind _ _ (secondIH _ _ _) (fun _ => keep_emit _)
  case ite prep condition yes no prepIH yesIH noIH =>
    rw [recipeStatement.eq_def]
    refine keep_bind _ _ keep_freshLabel (fun start => ?_)
    refine keep_bind _ _ keep_freshLabel (fun finish => ?_)
    refine keep_bind _ _ (keep_emit _) (fun _ => ?_)
    refine keep_bind _ _ (keep_addNode _ _ _ _ _ _ (by simp)) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact prepIH _ _ _
      | exact yesIH _ _ _
      | exact noIH _ _ _
      | exact keep_emit _
      | exact keep_freshLabel
      | exact keep_addNode _ _ _ _ _ _ (by simp)
      | exact keep_expression _ _ _
      | refine keep_bind _ _ ?_ (fun value => ?_)
  case «while» prep condition annotation body prepIH bodyIH =>
    rw [recipeStatement.eq_def]
    refine keep_bind _ _ keep_freshLabel (fun start => ?_)
    refine keep_bind _ _ keep_freshLabel (fun finish => ?_)
    refine keep_bind _ _ (keep_emit _) (fun _ => ?_)
    refine keep_bind _ _ (keep_addNode _ _ _ _ _ _ (by simp)) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact prepIH _ _ _
      | exact bodyIH _ _ _
      | exact keep_emit _
      | exact keep_freshLabel
      | exact keep_addNode _ _ _ _ _ _ (by simp)
      | exact keep_expression _ _ _
      | refine keep_bind _ _ ?_ (fun value => ?_)
  all_goals
    rw [recipeStatement.eq_def]
    refine keep_bind _ _ keep_freshLabel (fun start => ?_)
    refine keep_bind _ _ keep_freshLabel (fun finish => ?_)
    refine keep_bind _ _ (keep_emit _) (fun _ => ?_)
    refine keep_bind _ _ (keep_addNode _ _ _ _ _ _ (by simp)) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact keep_pure _
      | exact keep_emit _
      | exact keep_lift _
      | exact keep_error _
      | exact keep_expression _ _ _
      | exact keep_slot _ _ _ _
      | exact keep_call _ _ _ _ _ _
      | exact keep_writeHome _ _ _ _
      | exact keep_fieldAddress _ _ _ _
      | exact keep_memoryAt _ _ _ _ _
      | exact keep_freshLabel
      | exact keep_addNode _ _ _ _ _ _ (by simp)
      | refine keep_forIn _ _ _ (fun value acc => ?_)
      | refine keep_bind _ _ ?_ (fun value => ?_)
      | split


theorem keep_ingress (ctx : Context) : KeepsEnd (ingress ctx) := by
  unfold ingress
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  repeat' first
    | exact keep_pure _
    | exact keep_lift _
    | exact keep_slot _ _ _ _
    | exact keep_memoryAt _ _ _ _ _
    | exact keep_constant _ _
    | exact keep_emit _
    | refine keep_forIn _ _ _ (fun value acc => ?_)
    | refine keep_bind _ _ ?_ (fun value => ?_)

theorem keep_lowerFunction (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    KeepsEnd (recipeFunction options p allocation fn) := by
  unfold recipeFunction
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  repeat' first
    | exact keep_pure _
    | exact keep_lift _
    | exact keep_error _
    | exact keep_slot _ _ _ _
    | exact keep_memoryAt _ _ _ _ _
    | exact keep_constant _ _
    | exact keep_emit _
    | exact keep_ingress _
    | exact keep_statement _ _ _ _ _
    | exact keep_addNode _ _ _ _ _ _ (by intro _; rfl)
    | refine keep_forIn _ _ _ (fun value acc => ?_)
    | refine keep_bind _ _ ?_ (fun value => ?_)
    | split

theorem lowerFunction_endLabels (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate)
    (fn : Function) (fresh : Nat) (output : BuildState)
    (run : recipeFunctionState options p allocation fn fresh = .ok output) : EndLabels output := by
  cases built : (recipeFunction options p allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, built, bind, Except.bind] at run
  | ok pair =>
    rcases pair with ⟨value, state⟩
    have same : state = output := by
      simpa only [recipeFunctionState, built, bind, Except.bind, pure, Except.pure,
        Except.ok.injEq] using run
    subst output
    have preserved := keep_lowerFunction options p allocation fn
    unfold KeepsEnd at preserved
    exact preserved {fresh} state value built (by simp [EndLabels])

theorem lowerFunctions_endLabels (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate)
    (functions : List Function) (fresh : Nat) (output : BuildState)
    (run : recipeFunctions options p allocation functions fresh = .ok output) : EndLabels output := by
  induction functions generalizing fresh output with
  | nil => cases run; simp [EndLabels]
  | cons fn functions ih =>
    cases first : recipeFunctionState options p allocation fn fresh with
    | error e => simp [recipeFunctions, first, bind, Except.bind] at run
    | ok head =>
      cases rest : recipeFunctions options p allocation functions head.fresh with
      | error e => simp [recipeFunctions, first, rest, bind, Except.bind] at run
      | ok tail =>
        have same : appendFunction head tail = output := by
          simpa only [recipeFunctions, first, rest, bind, Except.bind, pure, Except.pure,
            Except.ok.injEq] using run
        subst output
        intro node member ended
        rcases List.mem_append.mp member with firstMember | restMember
        · exact lowerFunction_endLabels options p allocation fn fresh head first node
            (List.mem_reverse.mp firstMember) ended
        · exact ih head.fresh tail rest node restMember ended

theorem lowerProgram_endLabels (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate)
    (output : BuildState) (run : recipeProgram options p allocation = .ok output) : EndLabels output := by
  cases rootLookup : p.function p.entry.function with
  | error e => simp [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at run
  | ok root =>
    apply lowerFunctions_endLabels options p allocation
      (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0 output
    simpa only [recipeProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] using run

#print axioms lowerProgram_endLabels
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
