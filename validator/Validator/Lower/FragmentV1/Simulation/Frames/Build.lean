import Validator.Lower.FragmentV1.Simulation.Contracts

/-!
[observed] Writer-law proofs adapted from the concurrent statement lane’s
`Simulation/Statements/Build.lean` (read 2026-10-25 UTC).
[inferred] The recipe builder accumulates three lists in reverse order. These
writer laws isolate an expression or statement from preceding code without
changing its fresh-label supply.
-- @ref LLP 0002.003#34-producers — extract actual builder slices from the syntactic certificate.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate

set_option backward.isDefEq.respectTransparency false

def appendTail (head tail : BuildState) : BuildState :=
  { head with
    items := head.items ++ tail.items
    nodes := head.nodes ++ tail.nodes
    calls := head.calls ++ tail.calls }

@[simp] theorem appendTail_assoc (a b c : BuildState) :
    appendTail (appendTail a b) c = appendTail a (appendTail b c) := by
  simp [appendTail, List.append_assoc]

/-- Previous code and metadata are write-only to recipe actions. -/
def Tail (action : Build α) : Prop :=
  ∀ head tail, action.run (appendTail head tail) =
    (action.run head).map (fun (value, output) => (value, appendTail output tail))

theorem tail_pure (value : α) : Tail (pure value) := by intro head tail; rfl

theorem tail_lift (action : LowerM α) : Tail (monadLift action) := by
  intro head tail
  cases action <;> rfl

theorem tail_bind (action : Build α) (next : α → Build β)
    (ha : Tail action) (hb : ∀ value, Tail (next value)) : Tail (action >>= next) := by
  intro head tail
  simp only [StateT.run_bind]
  rw [ha head tail]
  cases he : action.run head with
  | error e => rfl
  | ok result =>
    rcases result with ⟨value, output⟩
    exact hb value output tail

theorem tail_emit (item : Item) : Tail (emit item) := by intro head tail; rfl

theorem tail_freshLabel : Tail freshLabel := by intro head tail; rfl

theorem tail_addNode (ctx : Context) (path : List Nat) (source : ControlPoint)
    (startLabel endLabel : String) (exits : Exits) :
    Tail (addNode ctx path source startLabel endLabel exits) := by intro head tail; rfl

theorem tail_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : Tail yes) (hn : Tail no) : Tail (if condition then yes else no) := by
  split <;> assumption

theorem tail_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, Tail (body value acc)) : Tail (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact tail_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact tail_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact tail_pure _
      | yield result => exact ih result)

theorem tail_constant (dst : Arm64.Reg) (value : Addr) : Tail (constant dst value) := by
  unfold constant
  apply tail_bind _ _ (tail_emit _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply tail_bind
  · apply tail_forIn
    intro k acc
    split
    · exact tail_bind _ _ (tail_emit _) (fun _ => tail_pure _)
    · exact tail_pure _
  · intro _; exact tail_pure _

theorem tail_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg)
    (offset : Nat) : Tail (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact tail_emit _
  · exact tail_bind _ _ (tail_constant _ _) (fun _ =>
      tail_bind _ _ (tail_emit _) (fun _ => tail_emit _))

theorem tail_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    Tail (slot load r frame offset) := tail_memoryAt _ _ _ _ _

theorem tail_normalize (r : Arm64.Reg) (ty : Ty) : Tail (normalize r ty) := by
  unfold normalize
  split
  · exact tail_emit _
  · exact tail_pure _

theorem tail_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    Tail (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact tail_emit _
  · exact tail_pure _

theorem tail_readHome (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tail (readHome frame home dst) := by
  unfold readHome
  split
  · exact tail_bind _ _ (tail_slot _ _ _ _) (fun _ =>
      tail_bind _ _ (tail_lift _) (fun _ => tail_memoryAt _ _ _ _ _))
  · split
    · exact tail_emit _
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_memoryAt _ _ _ _ _)

theorem tail_writeHome (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    Tail (writeHome frame home src) := by
  unfold writeHome
  split
  · exact tail_bind _ _ (tail_slot _ _ _ _) (fun _ =>
      tail_bind _ _ (tail_lift _) (fun _ => tail_memoryAt _ _ _ _ _))
  · split
    · exact tail_emit _
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_memoryAt _ _ _ _ _)

theorem tail_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    Tail (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  dsimp only
  split
  · intro head tail; rfl
  · split
    · split
      · exact tail_constant _ _
      · exact tail_emit _
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_slot _ _ _ _)

set_option maxHeartbeats 2000000
attribute [local irreducible] expression

theorem tail_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    Tail (expression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [expression]
    split
    · intro head tail; rfl
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_readHome _ _ _)
  | lit value =>
    cases value <;> rw [expression] <;> split <;>
      first | exact tail_constant _ _ | (intro head tail; rfl)
  | len buffer =>
    rw [expression]
    split
    · intro head tail; rfl
    · exact tail_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := tail_expression ctx (depth+1) arg
    rw [expression]
    split
    · intro head tail; rfl
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact tail_pure _
        | exact tail_emit _
        | exact tail_lift _
        | exact tail_normalize _ _
        | exact tail_signedExtend _ _ _
        | (refine tail_bind _ _ ?_ (fun value => ?_))
        | apply tail_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := tail_expression ctx (depth+1) lhs
    have hb := tail_expression ctx (depth+1) rhs
    rw [expression]
    split
    · intro head tail; rfl
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact tail_pure _
        | exact tail_emit _
        | exact tail_lift _
        | exact tail_normalize _ _
        | exact tail_signedExtend _ _ _
        | exact tail_slot _ _ _ _
        | (refine tail_bind _ _ ?_ (fun value => ?_))
        | split
        | (intro head tail; rfl)))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := tail_expression ctx (depth+1) lhs
    all_goals have hb := tail_expression ctx (depth+1) rhs
    all_goals rw [expression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_freshLabel
      | (refine tail_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := tail_expression ctx (depth+1) arg
    all_goals rw [expression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_lift _
      | exact tail_constant _ _
      | exact tail_normalize _ _
      | exact tail_signedExtend _ _ _
      | exact tail_freshLabel
      | (refine tail_bind _ _ ?_ (fun value => ?_))
      | apply tail_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [expression]
    all_goals split <;> (intro head tail; rfl)
termination_by structural expr

theorem tail_spill (frame : FunctionFrame) (load : Bool) : Tail (spill frame load) := by
  unfold spill
  apply tail_bind
  · apply tail_forIn
    intro home acc
    split
    · exact tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_pure _)
    · exact tail_pure _
  · intro _; exact tail_pure _

theorem tail_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tail (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact tail_slot _ _ _ _
  · exact tail_bind _ _ (tail_constant _ _) (fun _ => tail_emit _)

theorem tail_prepareArgument (ctx : Context) (callee : FunctionFrame)
    (param : Param) (arg : CallArg) : Tail (prepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> simp only [prepareArgument]
  all_goals (repeat' (first
    | exact tail_pure _
    | exact tail_emit _
    | exact tail_lift _
    | exact tail_expression _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_bufferPart _ _ _ _
    | exact tail_homePointer _ _ _
    | apply tail_forIn
    | apply tail_bind
    | (intro value)
    | split
    | (intro head tail; rfl)))

theorem tail_addCall (site : SymbolicCall) :
    Tail (modify fun s => {s with calls := site :: s.calls} : Build Unit) := by
  intro head tail
  rfl

theorem tail_error (error : CompileError) : Tail (throw error : Build α) := by
  intro head tail
  rfl

theorem tail_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) :
    Tail (call ctx path continuation dst name args) := by
  unfold call
  repeat' first
    | exact tail_pure _
    | exact tail_emit _
    | exact tail_lift _
    | exact tail_spill _ _
    | exact tail_prepareArgument _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_writeHome _ _ _
    | exact tail_freshLabel
    | exact tail_addCall _
    | exact tail_error _
    | apply tail_forIn
    | apply tail_bind
    | (intro value)
    | split
    | (intro head tail; simp [appendTail, StateT.run, StateT.bind, StateT.pure, pure, Except.pure])

theorem tail_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    Tail (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  refine tail_bind _ _ (tail_constant _ _) (fun _ => ?_)
  refine tail_bind _ _ (tail_emit _) (fun _ => ?_)
  refine tail_bind _ _ (tail_bufferPart _ _ _ _) (fun _ => ?_)
  refine tail_bind _ _ (tail_emit _) (fun _ => ?_)
  split
  · exact tail_bind _ _ (tail_constant _ _) (fun _ => tail_emit _)
  · exact tail_pure _

theorem tail_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    Tail (statement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  case seq first second firstIH secondIH =>
    rw [statement.eq_def]
    refine tail_bind _ _ tail_freshLabel (fun start => ?_)
    refine tail_bind _ _ tail_freshLabel (fun finish => ?_)
    refine tail_bind _ _ (tail_emit _) (fun _ => ?_)
    refine tail_bind _ _ (tail_addNode _ _ _ _ _ _) (fun _ => ?_)
    dsimp only
    refine tail_bind _ _ (firstIH _ _ _) (fun _ => ?_)
    exact tail_bind _ _ (secondIH _ _ _) (fun _ => tail_emit _)
  case ite prep condition yes no prepIH yesIH noIH =>
    rw [statement.eq_def]
    refine tail_bind _ _ tail_freshLabel (fun start => ?_)
    refine tail_bind _ _ tail_freshLabel (fun finish => ?_)
    refine tail_bind _ _ (tail_emit _) (fun _ => ?_)
    refine tail_bind _ _ (tail_addNode _ _ _ _ _ _) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact prepIH _ _ _
      | exact yesIH _ _ _
      | exact noIH _ _ _
      | exact tail_emit _
      | exact tail_freshLabel
      | exact tail_addNode _ _ _ _ _ _
      | exact tail_expression _ _ _
      | refine tail_bind _ _ ?_ (fun value => ?_)
  case «while» prep condition annotation body prepIH bodyIH =>
    rw [statement.eq_def]
    refine tail_bind _ _ tail_freshLabel (fun start => ?_)
    refine tail_bind _ _ tail_freshLabel (fun finish => ?_)
    refine tail_bind _ _ (tail_emit _) (fun _ => ?_)
    refine tail_bind _ _ (tail_addNode _ _ _ _ _ _) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact prepIH _ _ _
      | exact bodyIH _ _ _
      | exact tail_emit _
      | exact tail_freshLabel
      | exact tail_addNode _ _ _ _ _ _
      | exact tail_expression _ _ _
      | refine tail_bind _ _ ?_ (fun value => ?_)
  all_goals
    rw [statement.eq_def]
    refine tail_bind _ _ tail_freshLabel (fun start => ?_)
    refine tail_bind _ _ tail_freshLabel (fun finish => ?_)
    refine tail_bind _ _ (tail_emit _) (fun _ => ?_)
    refine tail_bind _ _ (tail_addNode _ _ _ _ _ _) (fun _ => ?_)
    dsimp only
    repeat' first
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_lift _
      | exact tail_error _
      | exact tail_expression _ _ _
      | exact tail_slot _ _ _ _
      | exact tail_call _ _ _ _ _ _
      | exact tail_writeHome _ _ _
      | exact tail_fieldAddress _ _ _ _
      | exact tail_memoryAt _ _ _ _ _
      | exact tail_freshLabel
      | exact tail_addNode _ _ _ _ _ _
      | refine tail_forIn _ _ _ (fun value acc => ?_)
      | refine tail_bind _ _ ?_ (fun value => ?_)
      | split

/-- A successful isolated run is the exact suffix of a run with earlier output. -/
theorem isolate {action : Build α} (ha : Tail action) {input output : BuildState} {value : α}
    (h : action.run input = .ok (value, output)) :
    ∃ isolated, action.run {fresh := input.fresh} = .ok (value, isolated) ∧
      output = appendTail isolated input := by
  have he : appendTail {fresh := input.fresh} input = input := by
    cases input
    rfl
  have hx := ha {fresh := input.fresh} input
  rw [he, h] at hx
  cases hr : action.run {fresh := input.fresh} with
  | error e => simp [hr, Except.map] at hx
  | ok result =>
    rcases result with ⟨result, isolated⟩
    simp only [hr, Except.map, Except.ok.injEq, Prod.mk.injEq] at hx
    exact ⟨isolated, by rw [hx.1], hx.2⟩

#print axioms isolate
end Validator.Lower.FragmentV1.Simulation.Frames
