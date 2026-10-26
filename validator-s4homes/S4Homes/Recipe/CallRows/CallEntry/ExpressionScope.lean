import S4Homes.Recipe.CallRows.OperandShape
import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.LocalLabels

/-!
[inferred] Expression builders define every symbolic branch target they use.
The temporary allowed-label list exposes a control recipe until its final
mark closes the label. Existing recipeExpression correctness remains a premise.
-- @ref LLP 0002.003#118-s4-the-route — prove syntactic closure of configured recipeExpression labels.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option backward.isDefEq.respectTransparency false

def OpenRef (pools allowed : List Name) (items : List Item) : Item → Prop
  | .branch _ target | .branchCond _ target | .compareBranch _ _ _ target =>
      .label target ∈ items ∨ target ∈ allowed
  | .adr _ target => target ∈ pools
  | _ => True

def OpenRefs (pools allowed : List Name) (items : List Item) : Prop :=
  ∀ item ∈ items, OpenRef pools allowed items item

def ScopedAction (pools allowed : List Name) (action : Build α) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    ∃ items, output.items = items ++ input.items ∧ OpenRefs pools allowed items.reverse

theorem openRef_extend {pools allowed : List Name} {xs ys : List Item} {item : Item}
    (subset : ∀ name, Item.label name ∈ xs → Item.label name ∈ ys)
    (h : OpenRef pools allowed xs item) : OpenRef pools allowed ys item := by
  cases item <;> first | exact h | exact h.imp (subset _) id

theorem openRefs_append {pools allowed : List Name} {xs ys : List Item}
    (left : OpenRefs pools allowed xs) (right : OpenRefs pools allowed ys) :
    OpenRefs pools allowed (xs ++ ys) := by
  intro item member
  rcases List.mem_append.mp member with first | last
  · exact openRef_extend (fun _ h => List.mem_append_left _ h) (left item first)
  · exact openRef_extend (fun _ h => List.mem_append_right _ h) (right item last)

theorem scoped_pure {pools allowed : List Name} (value : α) : ScopedAction pools allowed (pure value) := by
  intro input result output run
  cases run
  exact ⟨[], rfl, by intro item member; cases member⟩

theorem scoped_lift {pools allowed : List Name} (action : LowerM α) :
    ScopedAction pools allowed (monadLift action : Build α) := by
  intro input result output run
  cases action with
  | error message => cases run
  | ok value => cases run; exact ⟨[], rfl, by intro item member; cases member⟩

theorem scoped_error {pools allowed : List Name} (error : CompileError) :
    ScopedAction pools allowed (throw error : Build α) := by
  intro input value output run
  cases run

theorem scoped_bind {pools allowed : List Name} (action : Build α) (next : α → Build β)
    (ha : ScopedAction pools allowed action) (hb : ∀ value, ScopedAction pools allowed (next value)) :
    ScopedAction pools allowed (action >>= next) := by
  intro input result output run
  obtain ⟨value, middle, first, last⟩ := run_bind_ok run
  obtain ⟨left, leftItems, leftScope⟩ := ha input value middle first
  obtain ⟨right, rightItems, rightScope⟩ := hb value middle result output last
  exact ⟨right ++ left, by rw [rightItems, leftItems, List.append_assoc],
    by simpa only [List.reverse_append] using openRefs_append leftScope rightScope⟩

theorem scoped_fresh {pools allowed : List Name} : ScopedAction pools allowed freshLabel := by
  intro input value output run
  cases run
  exact ⟨[], rfl, by intro item member; cases member⟩

theorem scoped_emit {pools allowed : List Name} (item : Item)
    (ref : match item with
      | .branch _ target | .branchCond _ target | .compareBranch _ _ _ target => target ∈ allowed
      | .adr _ target => target ∈ pools
      | _ => True) : ScopedAction pools allowed (emit item) := by
  intro input value output run
  cases run
  refine ⟨[item], rfl, ?_⟩
  intro other member
  have same : other = item := by simpa using member
  subst other
  cases item <;> first | trivial | exact ref | exact Or.inr ref

theorem scoped_forIn {pools allowed : List Name} (xs : List α) (initial : β)
    (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, ScopedAction pools allowed (body value acc)) :
    ScopedAction pools allowed (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact scoped_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact scoped_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact scoped_pure _
      | yield result => exact ih result)

theorem scoped_end_label {pools allowed : List Name} (action : Build Unit) (label : Label)
    (h : ScopedAction pools (label :: allowed) action) :
    ScopedAction pools allowed (do action; mark label) := by
  intro input value output run
  obtain ⟨_, middle, first, last⟩ := run_bind_ok run
  obtain ⟨items, itemEq, scope⟩ := h input () middle first
  cases last
  refine ⟨.label label :: items, by simp only [itemEq, List.cons_append], ?_⟩
  simp only [List.reverse_cons]
  intro item member
  rcases List.mem_append.mp member with earlier | last
  · have ref := scope item earlier
    cases item with
    | label name | instruction i => all_goals trivial
    | adr r target => exact ref
    | branch link target | branchCond cond target | compareBranch width nz r target =>
      all_goals
        rcases ref with localLabel | externalLabel
        · exact Or.inl (List.mem_append_left _ localLabel)
        · rcases List.mem_cons.mp externalLabel with rfl | outside
          · exact Or.inl (List.mem_append_right _ (by simp))
          · exact Or.inr outside
  · have same : item = Item.label label := List.mem_singleton.mp last
    subst item
    trivial

theorem scoped_constant {pools allowed : List Name} (dst : Arm64.Reg) (value : Addr) :
    ScopedAction pools allowed (constant dst value) := by
  unfold constant
  apply scoped_bind _ _ (scoped_emit _ (by trivial))
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply scoped_bind
  · apply scoped_forIn
    intro k acc
    split
    · exact scoped_bind _ _ (scoped_emit _ (by trivial)) (fun _ => scoped_pure _)
    · exact scoped_pure _
  · intro _; exact scoped_pure _

theorem scoped_memoryAt {pools allowed : List Name} (load : Bool) (size : Arm64.Size)
    (rt base : Arm64.Reg) (offset : Nat) : ScopedAction pools allowed (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact scoped_emit _ (by trivial)
  · exact scoped_bind _ _ (scoped_constant _ _) (fun _ =>
      scoped_bind _ _ (scoped_emit _ (by trivial)) (fun _ => scoped_emit _ (by trivial)))

theorem scoped_slot {pools allowed : List Name} (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame)
    (offset : Nat) : ScopedAction pools allowed (slot load r frame offset) := scoped_memoryAt _ _ _ _ _

theorem scoped_normalize {pools allowed : List Name} (r : Arm64.Reg) (ty : Ty) :
    ScopedAction pools allowed (normalize r ty) := by
  unfold normalize
  split
  · exact scoped_emit _ (by trivial)
  · exact scoped_pure _

theorem scoped_signedExtend {pools allowed : List Name} (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    ScopedAction pools allowed (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact scoped_emit _ (by trivial)
  · exact scoped_pure _

theorem scoped_readHome {pools allowed : List Name} (options : LoweringOptions)
    (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    ScopedAction pools allowed (readHome options frame home dst) := by
  unfold readHome
  repeat' first
    | exact scoped_pure _
    | exact scoped_lift _
    | exact scoped_slot _ _ _ _
    | exact scoped_emit _ (by trivial)
    | exact scoped_memoryAt _ _ _ _ _
    | refine scoped_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)
    | split

theorem scoped_bufferPart (ctx : Context) (allowed : List Name) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    ScopedAction (ctx.program.constants.map (·.name)) allowed (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  dsimp only
  split
  · exact scoped_error _
  · split
    · rename_i pool found
      split
      · exact scoped_constant _ _
      · exact scoped_emit _ (List.mem_map.mpr ⟨pool, List.mem_of_find?_eq_some found, rfl⟩)
    · exact scoped_bind _ _ (scoped_lift _) (fun _ => scoped_slot _ _ _ _)

theorem scope_bind_ite {α β : Type} (condition : Prop) [Decidable condition]
    (yes no : Build α) (next : α → Build β) :
    (if condition then yes else no) >>= next =
      (if condition then yes >>= next else no >>= next) := by split <;> rfl

theorem scoped_shortCircuit {pools allowed : List Name} (left right : Build Unit) (label : Label)
    (shortTrue : Bool) (ha : ScopedAction pools (label::allowed) left)
    (hb : ScopedAction pools (label::allowed) right) :
    ScopedAction pools allowed (do left; emit (.compareBranch .x64 shortTrue 0 label); right; mark label) := by
  have headScope : ScopedAction pools (label::allowed)
      (do left; emit (.compareBranch .x64 shortTrue 0 label); right) :=
    scoped_bind _ _ ha (fun _ => scoped_bind _ _ (scoped_emit _ (by simp)) (fun _ => hb))
  simpa only [bind_assoc] using scoped_end_label _ label headScope

theorem scoped_rangeTail {pools allowed : List Name} (first second : Build Unit) (failed done : Label)
    (hf : ScopedAction pools (failed::done::allowed) first)
    (hs : ScopedAction pools (failed::done::allowed) second) :
    ScopedAction pools allowed (do
      first
      second
      constant 0 1
      emit (.branch false done)
      mark failed
      constant 0 0
      mark done) := by
  have headScope : ScopedAction pools (failed::done::allowed)
      (do first; second; constant 0 1; emit (.branch false done)) :=
    scoped_bind _ _ hf (fun _ => scoped_bind _ _ hs (fun _ =>
      scoped_bind _ _ (scoped_constant _ _) (fun _ => scoped_emit _ (by simp))))
  have marked := scoped_end_label _ failed headScope
  have middle := scoped_bind _ _ marked (fun _ => scoped_constant 0 0)
  simpa only [bind_assoc] using scoped_end_label _ done middle

theorem scoped_rhs (ctx : Context) (allowed : List Name) (depth : Nat) (rhs : Expr)
    (recursive : ScopedAction (ctx.program.constants.map (·.name)) allowed (recipeExpression ctx (depth+1) rhs)) :
    ScopedAction (ctx.program.constants.map (·.name)) allowed (rhsAction ctx depth rhs) := by
  have fallback : ScopedAction (ctx.program.constants.map (·.name)) allowed (do
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      recipeExpression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)) :=
    scoped_bind _ _ (scoped_slot _ _ _ _) (fun _ =>
      scoped_bind _ _ recursive (fun _ =>
        scoped_bind _ _ (scoped_emit _ (by trivial)) (fun _ => scoped_slot _ _ _ _)))
  unfold rhsAction
  cases rhs with
  | lit value => cases value <;> first | exact scoped_constant _ _ | exact fallback
  | «local» name =>
    dsimp only
    split
    · exact scoped_bind _ _ (scoped_lift _) (fun _ => scoped_readHome _ _ _ _)
    · exact fallback
  | len buffer =>
    dsimp only
    split
    · exact scoped_bufferPart _ _ _ _ _
    · exact fallback
  | _ => exact fallback

set_option maxHeartbeats 2000000
attribute [local irreducible] recipeExpression ScopedAction

theorem expression_scoped (ctx : Context) (allowed : List Name) (depth : Nat) (expr : Expr) :
    ScopedAction (ctx.program.constants.map (·.name)) allowed (recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · exact scoped_error _
    · exact scoped_bind _ _ (scoped_lift _) (fun _ => scoped_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact scoped_constant _ _ | exact scoped_error _
  | len buffer =>
    rw [recipeExpression]
    split
    · exact scoped_error _
    · exact scoped_bufferPart _ _ _ _ _
  | unary op sign arg =>
    have ha := expression_scoped ctx allowed (depth+1) arg
    rw [recipeExpression]
    split
    · exact scoped_error _
    · cases op
      all_goals repeat' first
        | assumption
        | exact scoped_pure _
        | exact scoped_emit _ (by trivial)
        | exact scoped_lift _
        | exact scoped_normalize _ _
        | exact scoped_signedExtend _ _ _
        | exact scoped_error _
        | refine scoped_bind _ _ ?_ (fun value => ?_)
        | (dsimp only; split)
  | binary op sign lhs rhs =>
    have ha := expression_scoped ctx allowed (depth+1) lhs
    have hb := expression_scoped ctx allowed (depth+1) rhs
    have operand := scoped_rhs ctx allowed depth rhs hb
    have suffix : ScopedAction (ctx.program.constants.map (·.name)) allowed (binarySuffix ctx op sign lhs) := by
      unfold binarySuffix
      refine scoped_bind _ _ (scoped_lift _) (fun ty => ?_)
      cases op
      all_goals repeat' first
        | exact scoped_pure _
        | exact scoped_emit _ (by trivial)
        | exact scoped_lift _
        | exact scoped_error _
        | exact scoped_normalize _ _
        | exact scoped_signedExtend _ _ _
        | refine scoped_bind _ _ ?_ (fun _ => ?_)
        | split
    rw [binary_shape]
    repeat' first
      | assumption
      | exact scoped_pure _
      | exact scoped_lift _
      | exact scoped_error _
      | refine scoped_bind _ _ ?_ (fun _ => ?_)
      | split
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try exact scoped_error _
    all_goals
      refine scoped_bind _ _ scoped_fresh (fun label => ?_)
      exact scoped_shortCircuit _ _ label _
        (expression_scoped ctx (label::allowed) (depth+1) lhs)
        (expression_scoped ctx (label::allowed) (depth+1) rhs)
  | boolNot arg | cast width sign arg =>
    all_goals have ha := expression_scoped ctx allowed (depth+1) arg
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try exact scoped_error _
    all_goals repeat' first
      | assumption
      | exact scoped_pure _
      | exact scoped_emit _ (by trivial)
      | exact scoped_lift _
      | exact scoped_constant _ _
      | exact scoped_normalize _ _
      | exact scoped_signedExtend _ _ _
      | exact scoped_error _
      | refine scoped_bind _ _ ?_ (fun value => ?_)
      | (dsimp only; split)
  | inRange sign arg lo hi =>
    rw [recipeExpression]
    split
    · exact scoped_error _
    · refine scoped_bind _ _ (expression_scoped ctx allowed (depth+1) arg) (fun _ => ?_)
      refine scoped_bind _ _ (scoped_lift _) (fun ty => ?_)
      dsimp only
      generalize lowerEq : (if sign == .signed then -((2^(bitsOf ty-1) : Nat) : Int) else (0 : Int)) = lower
      generalize upperEq : (if sign == .signed then ((2^(bitsOf ty-1) : Nat) : Int)-1 else ((2^bitsOf ty : Nat) : Int)-1) = upper
      split
      · exact scoped_constant _ _
      · refine scoped_bind _ _ (scoped_signedExtend _ _ _) (fun _ => ?_)
        refine scoped_bind _ _ scoped_fresh (fun failed => ?_)
        refine scoped_bind _ _ scoped_fresh (fun done => ?_)
        let first : Build Unit := if lower < lo then do
          constant 1 (BitVec.ofInt 64 lo)
          compare 0 1
          emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
          else pure ()
        let second : Build Unit := if hi < upper then do
          constant 1 (BitVec.ofInt 64 hi)
          compare 0 1
          emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
          else pure ()
        have firstScope : ScopedAction (ctx.program.constants.map (·.name)) (failed::done::allowed) first := by
          unfold first
          split
          all_goals repeat' first
            | exact scoped_pure _
            | exact scoped_emit _ (by trivial)
            | exact scoped_emit _ (by simp)
            | exact scoped_constant _ _
            | refine scoped_bind _ _ ?_ (fun value => ?_)
        have secondScope : ScopedAction (ctx.program.constants.map (·.name)) (failed::done::allowed) second := by
          unfold second
          split
          all_goals repeat' first
            | exact scoped_pure _
            | exact scoped_emit _ (by trivial)
            | exact scoped_emit _ (by simp)
            | exact scoped_constant _ _
            | refine scoped_bind _ _ ?_ (fun value => ?_)
        have scopeProof := scoped_rangeTail first second failed done firstScope secondScope
        simpa only [first, second, bind_assoc, scope_bind_ite, pure_bind] using scopeProof
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> exact scoped_error _
termination_by structural expr

theorem expression_refs_local (ctx : Context) (depth : Nat) (expr : Expr) (fresh : Nat) (output : BuildState)
    (run : (recipeExpression ctx depth expr).run {fresh} = .ok ((), output)) :
    LocalRefs (ctx.program.constants.map (·.name)) output.items.reverse := by
  have scopeProof := expression_scoped ctx [] depth expr
  unfold ScopedAction at scopeProof
  obtain ⟨items, itemEq, scope⟩ := scopeProof {fresh} () output run
  have itemsEq : output.items = items := by simpa only [List.append_nil] using itemEq
  rw [itemsEq]
  intro item member
  have ref := scope item member
  cases item with
  | label name | instruction i => all_goals trivial
  | adr r target => exact ref
  | branch link target | branchCond cond target | compareBranch width nz r target =>
    all_goals exact ref.resolve_right (by simp)

#print axioms expression_scoped
#print axioms expression_refs_local
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
