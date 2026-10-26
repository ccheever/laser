import S4Homes.Recipe.QRet.RowTail
import Validator.Lower.FragmentV1.Simulation.Statements.ExpressionTrace

/-!
[observed] S3's syntactic reference trace for the configured recipeExpression builder.
This proves local branch closure independently of the assumed ExpressionCorrect.
-- @ref LLP 0002.003#118-s4-the-route — retain exact local resolvers for configured expressions.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def CodeRef (item : Item) (target : Label) : Prop :=
  match item with
  | .branch _ name | .branchCond _ name | .compareBranch _ _ _ name => target = name
  | _ => False

def PoolRef (item : Item) (target : Label) : Prop :=
  match item with
  | .adr _ name => target = name
  | _ => False

def LocalBranches (items : List Item) : Prop :=
  ∀ item ∈ items, ∀ target, CodeRef item target → .label target ∈ items

def PoolReferences (items : List Item) (pools : List FragmentV1Machine.PoolOffset) : Prop :=
  ∀ item ∈ items, ∀ target, PoolRef item target → ∃ pool ∈ pools, pool.name = target

def Scoped (allowed : List Label) (items : List Item) : Prop :=
  ∀ item ∈ items, ∀ target, CodeRef item target → .label target ∈ items ∨ target ∈ allowed

theorem scoped_append {allowed : List Label} {xs ys : List Item}
    (hx : Scoped allowed xs) (hy : Scoped allowed ys) : Scoped allowed (xs++ys) := by
  intro item hm target ht
  rcases List.mem_append.mp hm with hm | hm
  · rcases hx item hm target ht with h | h
    · exact Or.inl (List.mem_append_left _ h)
    · exact Or.inr h
  · rcases hy item hm target ht with h | h
    · exact Or.inl (List.mem_append_right _ h)
    · exact Or.inr h

theorem poolReferences_append {pools : List FragmentV1Machine.PoolOffset} {xs ys : List Item}
    (hx : PoolReferences xs pools) (hy : PoolReferences ys pools) : PoolReferences (xs++ys) pools := by
  intro item hm target ht
  rcases List.mem_append.mp hm with hm | hm
  · exact hx item hm target ht
  · exact hy item hm target ht

def Produces (action : Build α) (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    ∃ items, output.items = items.reverse ++ input.items ∧
      Scoped allowed items ∧ PoolReferences items pools

theorem produces_pure (value : α) (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces (pure value) allowed pools := by
  intro input actual output h
  cases h
  exact ⟨[], rfl, by simp [Scoped], by simp [PoolReferences]⟩

theorem produces_lift (action : LowerM α) (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces (monadLift action) allowed pools := by
  intro input actual output h
  cases action with
  | error e => cases h
  | ok value =>
    cases h
    exact ⟨[], rfl, by simp [Scoped], by simp [PoolReferences]⟩

theorem produces_fresh (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces freshLabel allowed pools := by
  intro input actual output h
  cases h
  exact ⟨[], rfl, by simp [Scoped], by simp [PoolReferences]⟩

theorem produces_emit (item : Item) (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)
    (hc : Scoped allowed [item]) (hp : PoolReferences [item] pools) : Produces (emit item) allowed pools := by
  intro input actual output h
  cases h
  exact ⟨[item], rfl, hc, hp⟩

theorem produces_instruction (instruction : Arm64.Instr) (allowed : List Label)
    (pools : List FragmentV1Machine.PoolOffset) : Produces (ins instruction) allowed pools := by
  apply produces_emit
  · simp [Scoped, CodeRef]
  · simp [PoolReferences, PoolRef]

theorem produces_mark (name : Label) (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces (mark name) allowed pools := by
  apply produces_emit
  · simp [Scoped, CodeRef]
  · simp [PoolReferences, PoolRef]

theorem produces_bind (action : Build α) (next : α → Build β)
    (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)
    (ha : Produces action allowed pools) (hb : ∀ value, Produces (next value) allowed pools) :
    Produces (action >>= next) allowed pools := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, ha', hb'⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨middle, state⟩
  obtain ⟨xs, hx, hsx, hpx⟩ := ha input middle state ha'
  obtain ⟨ys, hy, hsy, hpy⟩ := hb middle state value output hb'
  exact ⟨xs++ys, by simp only [List.reverse_append, hy, hx, List.append_assoc],
    scoped_append hsx hsy, poolReferences_append hpx hpy⟩

theorem produces_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)
    (hy : Produces yes allowed pools) (hn : Produces no allowed pools) :
    Produces (if condition then yes else no) allowed pools := by split <;> assumption

theorem produces_close_mark (action : Build Unit) (target : Label) (allowed : List Label)
    (pools : List FragmentV1Machine.PoolOffset) (ha : Produces action (target::allowed) pools) :
    Produces (do action; mark target) allowed pools := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, ha', hb⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨result, state⟩
  obtain ⟨items, hi, hc, hp⟩ := ha input result state ha'
  have hout : output.items = .label target :: state.items := by cases hb; rfl
  refine ⟨items++[.label target], by simp [hout, hi, List.reverse_append], ?_, ?_⟩
  · intro item hm name href
    rcases List.mem_append.mp hm with hm | hm
    · rcases hc item hm name href with marked | external
      · exact Or.inl (List.mem_append_left _ marked)
      · rcases List.mem_cons.mp external with rfl | external
        · exact Or.inl (by simp)
        · exact Or.inr external
    · have he : item = .label target := List.mem_singleton.mp hm
      subst item
      exact False.elim href
  · exact poolReferences_append hp (by simp [PoolReferences, PoolRef])

theorem produces_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)
    (h : ∀ value acc, Produces (body value acc) allowed pools) :
    Produces (forIn xs initial body) allowed pools := by
  induction xs generalizing initial with
  | nil => exact produces_pure _ _ _
  | cons value xs ih =>
    rw [List.forIn_cons]
    apply produces_bind _ _ _ _ (h value initial)
    intro step
    cases step with
    | done result => exact produces_pure _ _ _
    | yield result => exact ih result

theorem produces_scoped_empty {action : Build α} {pools : List FragmentV1Machine.PoolOffset}
    (h : Produces action [] pools) {fresh : Nat} {value : α} {output : BuildState}
    (hr : action.run {fresh} = .ok (value, output)) :
    LocalBranches output.items.reverse ∧ PoolReferences output.items.reverse pools := by
  obtain ⟨items, hi, hc, hp⟩ := h {fresh} value output hr
  have he : output.items.reverse = items := by simp [hi]
  rw [he]
  refine ⟨?_, hp⟩
  intro item hm target ht
  exact (hc item hm target ht).resolve_right (by simp)

section Primitives
variable (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)

theorem produces_constant (dst : Arm64.Reg) (value : Addr) :
    Produces (constant dst value) allowed pools := by
  unfold constant
  apply produces_bind _ _ _ _ (produces_instruction _ _ _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply produces_bind
  · apply produces_forIn
    intro k acc
    split
    · exact produces_bind _ _ _ _ (produces_instruction _ _ _) (fun _ => produces_pure _ _ _)
    · exact produces_pure _ _ _
  · intro _; exact produces_pure _ _ _

theorem produces_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg) (offset : Nat) :
    Produces (memoryAt load size rt base offset) allowed pools := by
  unfold memoryAt
  split
  · exact produces_instruction _ _ _
  · exact produces_bind _ _ _ _ (produces_constant _ _ _ _) (fun _ =>
      produces_bind _ _ _ _ (produces_instruction _ _ _) (fun _ => produces_instruction _ _ _))

theorem produces_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    Produces (slot load r frame offset) allowed pools := produces_memoryAt _ _ _ _ _ _ _

theorem produces_normalize (r : Arm64.Reg) (ty : Ty) : Produces (normalize r ty) allowed pools := by
  unfold normalize
  split
  · exact produces_instruction _ _ _
  · exact produces_pure _ _ _

theorem produces_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    Produces (signedExtend r ty sign) allowed pools := by
  unfold signedExtend
  split
  · exact produces_instruction _ _ _
  · exact produces_pure _ _ _

theorem produces_readHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Produces (readHome options frame home dst) allowed pools := by
  unfold readHome
  repeat' first
    | exact produces_pure _ _ _
    | exact produces_instruction _ _ _
    | exact produces_lift _ _ _
    | exact produces_slot _ _ _ _ _ _
    | exact produces_memoryAt _ _ _ _ _ _ _
    | refine produces_bind _ _ _ _ ?_ (fun value => ?_)
    | apply produces_if
    | split

theorem produces_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg)
    (names : pools.map (·.name) = ctx.program.constants.map (·.name)) :
    Produces (bufferPart ctx buffer length dst) allowed pools := by
  unfold bufferPart
  dsimp only
  split
  · intro input value output h; cases h
  · split
    · rename_i pool found
      split
      · exact produces_constant _ _ _ _
      · apply produces_emit
        · simp [Scoped, CodeRef]
        · intro item hm target ht
          have he : item = .adr dst pool.name := List.mem_singleton.mp hm
          subst item
          have targetEq : target = pool.name := ht
          subst target
          have member : pool.name ∈ pools.map (·.name) := by
            rw [names]
            exact List.mem_map.mpr ⟨pool, List.mem_of_find?_eq_some found, rfl⟩
          exact List.mem_map.mp member
    · exact produces_bind _ _ _ _ (produces_lift _ _ _) (fun _ => produces_slot _ _ _ _ _ _)
end Primitives

private theorem builder_bind_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (next : α → Build β) :
    (if condition then yes else no) >>= next =
      if condition then yes >>= next else no >>= next := by split <;> rfl

theorem produces_operand (ctx : Context) (depth : Nat) (rhs : Expr) (fallback : Build Unit)
    (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)
    (names : pools.map (·.name) = ctx.program.constants.map (·.name))
    (good : Produces fallback allowed pools) : Produces (operandAction ctx depth rhs fallback) allowed pools := by
  cases rhs
  all_goals try (cases ‹Value›)
  all_goals simp only [operandAction]
  all_goals repeat' first
    | assumption
    | exact produces_pure _ _ _
    | exact produces_instruction _ _ _
    | exact produces_lift _ _ _
    | exact produces_constant _ _ _ _
    | exact produces_normalize _ _ _ _
    | exact produces_signedExtend _ _ _ _ _
    | exact produces_slot _ _ _ _ _ _
    | exact produces_readHome _ _ _ _ _ _
    | exact produces_bufferPart _ _ _ _ _ _ names
    | refine produces_bind _ _ _ _ ?_ (fun value => ?_)
    | split
    | (intro input value output h; cases h)

theorem produces_binary (ty : Ty) (op : BinOp) (sign : Signedness)
    (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces (R3.ExpressionProof.binaryAction ty op sign) allowed pools := by
  cases op <;> simp only [R3.ExpressionProof.binaryAction]
  all_goals repeat' first
    | assumption
    | exact produces_pure _ _ _
    | exact produces_instruction _ _ _
    | exact produces_lift _ _ _
    | exact produces_constant _ _ _ _
    | exact produces_normalize _ _ _ _
    | exact produces_signedExtend _ _ _ _ _
    | exact produces_slot _ _ _ _ _ _
    | exact produces_readHome _ _ _ _ _ _
    | refine produces_bind _ _ _ _ ?_ (fun value => ?_)
    | split
    | (intro input value output h; cases h)

attribute [local irreducible] recipeExpression

theorem expression_produces (ctx : Context) (depth : Nat) (expr : Expr)
    (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)
    (names : pools.map (·.name) = ctx.program.constants.map (·.name)) :
    Produces (recipeExpression ctx depth expr) allowed pools := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact produces_bind _ _ _ _ (produces_lift _ _ _) (fun _ => produces_readHome _ _ _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact produces_constant _ _ _ _ | (intro input value output h; cases h)
  | len buffer =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact produces_bufferPart _ _ _ _ _ _ names
  | unary op sign arg =>
    have ha := expression_produces ctx (depth+1) arg allowed pools names
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact produces_pure _ _ _
        | exact produces_instruction _ _ _
        | exact produces_lift _ _ _
        | exact produces_normalize _ _ _ _
        | exact produces_signedExtend _ _ _ _ _
        | (refine produces_bind _ _ _ _ ?_ (fun value => ?_))
        | apply produces_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := expression_produces ctx (depth+1) lhs allowed pools names
    have hb := expression_produces ctx (depth+1) rhs allowed pools names
    rw [binary_recipe]
    repeat' first
      | assumption
      | exact produces_operand _ _ _ _ _ _ names hb
      | exact produces_binary _ _ _ _ _
      | exact produces_pure _ _ _
      | exact produces_lift _ _ _
      | refine produces_bind _ _ _ _ ?_ (fun value => ?_)
      | split
      | (intro input value output h; cases h)
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals apply produces_bind _ _ _ _ (produces_fresh _ _)
    all_goals intro doneLabel
    all_goals have ha := expression_produces ctx (depth+1) lhs (doneLabel::allowed) pools names
    all_goals have hb := expression_produces ctx (depth+1) rhs (doneLabel::allowed) pools names
    all_goals have hc : ∀ nonzero, Produces (emit (.compareBranch .x64 nonzero 0 doneLabel)) (doneLabel::allowed) pools := by intro nonzero; apply produces_emit <;> simp [Scoped, CodeRef, PoolReferences, PoolRef]
    all_goals have rangePrefix (nonzero : Bool) := produces_bind _ _ _ _ ha (fun _ => produces_bind _ _ _ _ (hc nonzero) (fun _ => hb))
    all_goals have closed (nonzero : Bool) := produces_close_mark _ doneLabel allowed pools (rangePrefix nonzero)
    all_goals (first | simpa only [bind_assoc] using closed false | simpa only [bind_assoc] using closed true)
  | boolNot arg | cast width sign arg =>
    all_goals have ha := expression_produces ctx (depth+1) arg allowed pools names
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact produces_pure _ _ _
      | exact produces_instruction _ _ _
      | exact produces_lift _ _ _
      | exact produces_constant _ _ _ _
      | exact produces_normalize _ _ _ _
      | exact produces_signedExtend _ _ _ _ _
      | (refine produces_bind _ _ _ _ ?_ (fun value => ?_))))
  | inRange sign arg lo hi =>
    have ha := expression_produces ctx (depth+1) arg allowed pools names
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · apply produces_bind _ _ _ _ ha
      intro _
      apply produces_bind _ _ _ _ (produces_lift _ _ _)
      intro ty
      dsimp only
      apply produces_if
      · exact produces_constant _ _ _ _
      · apply produces_bind _ _ _ _ (produces_signedExtend _ _ _ _ _)
        intro _
        apply produces_bind _ _ _ _ (produces_fresh _ _)
        intro failed
        apply produces_bind _ _ _ _ (produces_fresh _ _)
        intro doneLabel
        let bits := bitsOf ty
        let domainLo : Int := if sign == .signed then -(2^(bits-1) : Nat) else 0
        let domainHi : Int := if sign == .signed then (2^(bits-1) : Nat)-1 else (2^bits : Nat)-1
        let rangePrefix : Build Unit := do
          if domainLo < lo then
            constant 1 (BitVec.ofInt 64 lo)
            S4Homes.compare 0 1
            emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
          if hi < domainHi then
            constant 1 (BitVec.ofInt 64 hi)
            S4Homes.compare 0 1
            emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
          constant 0 1
          emit (.branch false doneLabel)
        have hp : Produces rangePrefix (failed::doneLabel::allowed) pools := by
          dsimp only [rangePrefix]
          repeat' (first
            | exact produces_pure _ _ _
            | exact produces_instruction _ _ _
            | exact produces_constant _ _ _ _
            | (exact produces_emit _ _ _ (by simp [Scoped, CodeRef]) (by simp [PoolReferences, PoolRef]))
            | (refine produces_bind _ _ _ _ ?_ (fun value => ?_))
            | apply produces_if)
        have markedFailed := produces_close_mark rangePrefix failed (doneLabel::allowed) pools hp
        have zero := produces_bind _ _ _ _ markedFailed
          (fun _ => produces_constant (doneLabel::allowed) pools 0 0)
        have closed := produces_close_mark _ doneLabel allowed pools zero
        simpa only [rangePrefix, bits, domainLo, domainHi, bind_assoc, builder_bind_if] using closed
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (intro input value output h; cases h)
termination_by structural expr

theorem expression_references (ctx : Context) (depth : Nat) (expr : Expr)
    (pools : List FragmentV1Machine.PoolOffset)
    (names : pools.map (·.name) = ctx.program.constants.map (·.name))
    {fresh : Nat} {output : BuildState}
    (h : (recipeExpression ctx depth expr).run {fresh} = .ok ((), output)) :
    LocalBranches output.items.reverse ∧ PoolReferences output.items.reverse pools :=
  produces_scoped_empty (expression_produces ctx depth expr [] pools names) h


#print axioms expression_references
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
