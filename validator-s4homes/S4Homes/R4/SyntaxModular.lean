import S4Homes.R4.SyntaxFunction

/-!
[observed] Adapted from S3's `Simulation/Boundary/Modular.lean`.
[inferred] Transport its syntax argument to the actual S4 builder; S3's
certificate accumulator is a distinct type from the allocator accumulator.
-- @ref LLP 0002.003#118-s4-the-route — extract syntax from configured compilation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def appendBuild (s suffix_ : BuildState) : BuildState :=
  { s with items := s.items ++ suffix_.items
           nodes := s.nodes ++ suffix_.nodes
           calls := s.calls ++ suffix_.calls }

def Modular (action : Build α) : Prop :=
  ∀ s extra, action.run (appendBuild s extra) =
    (action.run s).map (fun (value,t) => (value,appendBuild t extra))

theorem modular_pure (value : α) : Modular (pure value) := by intro s extra; rfl

theorem modular_lift (action : LowerM α) : Modular (monadLift action : Build α) := by
  intro s extra
  cases action <;> rfl

theorem modular_bind (action : Build α) (next : α → Build β)
    (ha : Modular action) (hn : ∀ value, Modular (next value)) : Modular (action >>= next) := by
  intro s extra
  change (do let (v,t) ← action.run (appendBuild s extra); (next v).run t) =
    (do let (v,t) ← action.run s; (next v).run t).map _
  rw [ha s extra]
  cases hh : action.run s with
  | error e => rfl
  | ok pair =>
    rcases pair with ⟨v,t⟩
    simpa only [Except.map,bind,Except.bind] using hn v t extra

theorem modular_modify (f : BuildState → BuildState)
    (hf : ∀ s extra, f (appendBuild s extra) = appendBuild (f s) extra) : Modular (modify f) := by
  intro s extra
  change Except.ok ((),f (appendBuild s extra)) = Except.ok ((),appendBuild (f s) extra)
  rw [hf]

theorem modular_emit (item : Item) : Modular (emit item) :=
  modular_modify _ (by intro s extra; rfl)

theorem modular_fresh : Modular freshLabel := by intro s extra; rfl

theorem modular_forIn (xs : List α) (init : β) (f : α → β → Build (ForInStep β))
    (hf : ∀ a b, Modular (f a b)) : Modular (forIn xs init f) := by
  induction xs generalizing init with
  | nil => exact modular_pure _
  | cons x xs ih =>
    rw [List.forIn_cons]
    apply modular_bind _ _ (hf x init)
    intro step
    cases step with
    | done value => exact modular_pure _
    | yield value => exact ih value

theorem modular_for (xs : List α) (f : α → Build Unit) (hf : ∀ a, Modular (f a)) :
    Modular (do for a in xs do f a) := by
  apply modular_bind _ _ ?_ (fun _ => modular_pure _)
  apply modular_forIn
  intro a b
  exact modular_bind _ _ (hf a) (fun _ => modular_pure _)

theorem modular_ins (instruction : Arm64.Instr) : Modular (ins instruction) := modular_emit _
theorem modular_mark (label : Label) : Modular (mark label) := modular_emit _

theorem modular_constant (dst : Arm64.Reg) (v : Addr) : Modular (constant dst v) := by
  unfold constant
  apply modular_bind _ _ (modular_ins _)
  intro _
  apply modular_bind _ _ ?_ (fun _ => modular_pure _)
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply modular_forIn
  intro k b
  split
  · exact modular_bind _ _ (modular_ins _) (fun _ => modular_pure _)
  · exact modular_pure _

theorem modular_move (dst src : Arm64.Reg) : Modular (move dst src) := modular_ins _
theorem modular_add (dst lhs rhs : Arm64.Reg) : Modular (addReg dst lhs rhs) := modular_ins _

theorem modular_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg) (offset : Nat) :
    Modular (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact modular_ins _
  · exact modular_bind _ _ (modular_constant _ _) (fun _ =>
      modular_bind _ _ (modular_add _ _ _) (fun _ => modular_ins _))

theorem modular_slot (load : Bool) (reg : Arm64.Reg) (frame : FunctionFrame) (off : Nat) :
    Modular (slot load reg frame off) := modular_memoryAt _ _ _ _ _

theorem modular_normalize (reg : Arm64.Reg) (ty : Ty) : Modular (normalize reg ty) := by
  unfold normalize
  split
  · exact modular_ins _
  · exact modular_pure _

theorem modular_signed (reg : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    Modular (signedExtend reg ty sign) := by
  unfold signedExtend
  split
  · exact modular_ins _
  · exact modular_pure _

theorem modular_throw (e : CompileError) : Modular (throw e : Build α) := by
  intro s extra
  rfl

attribute [local irreducible] Modular StateT.bind StateT.pure StateT.lift

theorem modular_readHome (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) :
    Modular (readHome options frame h dst) := by
  unfold readHome
  repeat' first
    | exact modular_pure _
    | exact modular_move _ _
    | exact modular_memoryAt _ _ _ _ _
    | exact modular_slot _ _ _ _
    | exact modular_throw _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

theorem modular_writeHome (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (src : Arm64.Reg) :
    Modular (writeHome options frame h src) := by
  unfold writeHome
  repeat' first
    | exact modular_pure _
    | exact modular_move _ _
    | exact modular_memoryAt _ _ _ _ _
    | exact modular_slot _ _ _ _
    | exact modular_throw _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

theorem modular_bufferPart (ctx : S4Homes.Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    Modular (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  repeat' first
    | exact modular_pure _
    | exact modular_emit _
    | exact modular_constant _ _
    | exact modular_slot _ _ _ _
    | exact modular_throw _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

theorem modular_unary (ctx : S4Homes.Context) (depth : Nat) (op : UnOp) (sign : Signedness) (arg : Expr)
    (harg : Modular (expression ctx (depth+1) arg)) :
    Modular (expression ctx depth (.unary op sign arg)) := by
  rewrite [expression.eq_def]
  dsimp only
  repeat' first
    | assumption
    | exact modular_pure _
    | exact modular_ins _
    | exact modular_normalize _ _
    | exact modular_signed _ _ _
    | exact modular_throw _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

set_option maxHeartbeats 1000000 in
theorem modular_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) :
    Modular (expression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg =>
    have argGrow := modular_expression ctx (depth+1) arg
  case' binary op sign lhs rhs =>
    have lhsGrow := modular_expression ctx (depth+1) lhs
    have rhsGrow := modular_expression ctx (depth+1) rhs
  case' andThen lhs rhs =>
    have lhsGrow := modular_expression ctx (depth+1) lhs
    have rhsGrow := modular_expression ctx (depth+1) rhs
  case' orElse lhs rhs =>
    have lhsGrow := modular_expression ctx (depth+1) lhs
    have rhsGrow := modular_expression ctx (depth+1) rhs
  case' boolNot arg =>
    have argGrow := modular_expression ctx (depth+1) arg
  case' cast width sign arg =>
    have argGrow := modular_expression ctx (depth+1) arg
  case' inRange sign arg lo hi =>
    have argGrow := modular_expression ctx (depth+1) arg
  all_goals rewrite [expression.eq_def]
  all_goals dsimp only
  all_goals repeat' first
    | contradiction
    | assumption
    | exact modular_pure _
    | exact modular_ins _
    | exact modular_emit _
    | exact modular_fresh
    | exact modular_constant _ _
    | exact modular_move _ _
    | exact modular_slot _ _ _ _
    | exact modular_normalize _ _
    | exact modular_signed _ _ _
    | exact modular_readHome _ _ _ _
    | exact modular_bufferPart _ _ _ _
    | exact modular_throw _
    | exact modular_lift _
    | apply modular_bind
    | (intro)
    | split

termination_by structural expr

attribute [local semireducible] Modular

theorem modular_isolate (action : Build α) (hm : Modular action) (s t : BuildState) (value : α)
    (h : action.run s = .ok (value,t)) :
    ∃ output, action.run {fresh := s.fresh} = .ok (value,output) ∧ t = appendBuild output s := by
  have he := hm {fresh := s.fresh} s
  change action.run s = _ at he
  rw [h] at he
  cases hr : action.run {fresh := s.fresh} with
  | error e => simp [hr,Except.map] at he
  | ok pair =>
    rcases pair with ⟨v,output⟩
    have hp : value = v ∧ t = appendBuild output s := by simpa [hr,Except.map] using he
    obtain ⟨rfl,ht⟩ := hp
    exact ⟨output,rfl,ht⟩

#print axioms modular_expression
#print axioms modular_isolate
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
