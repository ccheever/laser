import S4Homes.R4.SyntaxModular

/-!
[observed] Adapted from S3's `Simulation/Boundary/NodeFree.lean`.
[inferred] Transport its syntax argument to the actual S4 builder; S3's
certificate accumulator is a distinct type from the allocator accumulator.
-- @ref LLP 0002.003#118-s4-the-route — extract syntax from configured compilation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def NodeFree (action : Build α) : Prop :=
  ∀ s value t, action.run s = .ok (value,t) → t.nodes = s.nodes

theorem nodeFree_pure (value : α) : NodeFree (pure value) := by
  intro s v t h
  have he := Except.ok.inj h
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj he
  rfl

theorem nodeFree_lift (action : LowerM α) : NodeFree (monadLift action : Build α) := by
  intro s v t h
  cases action with
  | error e => contradiction
  | ok value =>
    obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
    rfl

theorem nodeFree_bind (action : Build α) (next : α → Build β)
    (ha : NodeFree action) (hn : ∀ value, NodeFree (next value)) : NodeFree (action >>= next) := by
  intro s value t h
  obtain ⟨v,middle,hm,ht⟩ := bind_run_success action next s t value h
  exact (hn v middle value t ht).trans (ha s v middle hm)

theorem nodeFree_modify (f : BuildState → BuildState) (hf : ∀ s, (f s).nodes = s.nodes) :
    NodeFree (modify f) := by
  intro s v t h
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
  exact hf s

theorem nodeFree_emit (item : Item) : NodeFree (emit item) := nodeFree_modify _ (by intro s; rfl)

theorem nodeFree_fresh : NodeFree freshLabel := by
  intro s v t h
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
  rfl

theorem nodeFree_forIn (xs : List α) (init : β) (f : α → β → Build (ForInStep β))
    (hf : ∀ a b, NodeFree (f a b)) : NodeFree (forIn xs init f) := by
  induction xs generalizing init with
  | nil => exact nodeFree_pure _
  | cons x xs ih =>
    rw [List.forIn_cons]
    apply nodeFree_bind _ _ (hf x init)
    intro step
    cases step with
    | done value => exact nodeFree_pure _
    | yield value => exact ih value

theorem nodeFree_for (xs : List α) (f : α → Build Unit) (hf : ∀ a, NodeFree (f a)) :
    NodeFree (do for a in xs do f a) := by
  apply nodeFree_bind _ _ ?_ (fun _ => nodeFree_pure _)
  apply nodeFree_forIn
  intro a b
  exact nodeFree_bind _ _ (hf a) (fun _ => nodeFree_pure _)

theorem nodeFree_ins (instruction : Arm64.Instr) : NodeFree (ins instruction) := nodeFree_emit _
theorem nodeFree_mark (label : Label) : NodeFree (mark label) := nodeFree_emit _

theorem nodeFree_constant (dst : Arm64.Reg) (v : Addr) : NodeFree (constant dst v) := by
  unfold constant
  apply nodeFree_bind _ _ (nodeFree_ins _)
  intro _
  apply nodeFree_bind _ _ ?_ (fun _ => nodeFree_pure _)
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply nodeFree_forIn
  intro k b
  split
  · exact nodeFree_bind _ _ (nodeFree_ins _) (fun _ => nodeFree_pure _)
  · exact nodeFree_pure _

theorem nodeFree_move (dst src : Arm64.Reg) : NodeFree (move dst src) := nodeFree_ins _
theorem nodeFree_add (dst lhs rhs : Arm64.Reg) : NodeFree (addReg dst lhs rhs) := nodeFree_ins _

theorem nodeFree_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg) (offset : Nat) :
    NodeFree (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact nodeFree_ins _
  · exact nodeFree_bind _ _ (nodeFree_constant _ _) (fun _ =>
      nodeFree_bind _ _ (nodeFree_add _ _ _) (fun _ => nodeFree_ins _))

theorem nodeFree_slot (load : Bool) (reg : Arm64.Reg) (frame : FunctionFrame) (off : Nat) :
    NodeFree (slot load reg frame off) := nodeFree_memoryAt _ _ _ _ _

theorem nodeFree_normalize (reg : Arm64.Reg) (ty : Ty) : NodeFree (normalize reg ty) := by
  unfold normalize
  split
  · exact nodeFree_ins _
  · exact nodeFree_pure _

theorem nodeFree_signed (reg : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    NodeFree (signedExtend reg ty sign) := by
  unfold signedExtend
  split
  · exact nodeFree_ins _
  · exact nodeFree_pure _

theorem nodeFree_throw (e : CompileError) : NodeFree (throw e : Build α) := by
  intro s value t h
  contradiction

attribute [local irreducible] NodeFree StateT.bind StateT.pure StateT.lift

theorem nodeFree_readHome (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) :
    NodeFree (readHome options frame h dst) := by
  unfold readHome
  repeat' first
    | exact nodeFree_pure _
    | exact nodeFree_move _ _
    | exact nodeFree_memoryAt _ _ _ _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_writeHome (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (src : Arm64.Reg) :
    NodeFree (writeHome options frame h src) := by
  unfold writeHome
  repeat' first
    | exact nodeFree_pure _
    | exact nodeFree_move _ _
    | exact nodeFree_memoryAt _ _ _ _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_homePointer (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) :
    NodeFree (homePointer frame h dst) := by
  unfold homePointer
  split
  · exact nodeFree_slot _ _ _ _
  · exact nodeFree_bind _ _ (nodeFree_constant _ _) (fun _ => nodeFree_add _ _ _)

theorem nodeFree_bufferPart (ctx : S4Homes.Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    NodeFree (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  repeat' first
    | exact nodeFree_pure _
    | exact nodeFree_emit _
    | exact nodeFree_constant _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_unary (ctx : S4Homes.Context) (depth : Nat) (op : UnOp) (sign : Signedness) (arg : Expr)
    (harg : NodeFree (expression ctx (depth+1) arg)) :
    NodeFree (expression ctx depth (.unary op sign arg)) := by
  rewrite [expression.eq_def]
  dsimp only
  repeat' first
    | assumption
    | exact nodeFree_pure _
    | exact nodeFree_ins _
    | exact nodeFree_normalize _ _
    | exact nodeFree_signed _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

set_option maxHeartbeats 1000000 in
theorem nodeFree_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) :
    NodeFree (expression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  case' binary op sign lhs rhs =>
    have lhsGrow := nodeFree_expression ctx (depth+1) lhs
    have rhsGrow := nodeFree_expression ctx (depth+1) rhs
  case' andThen lhs rhs =>
    have lhsGrow := nodeFree_expression ctx (depth+1) lhs
    have rhsGrow := nodeFree_expression ctx (depth+1) rhs
  case' orElse lhs rhs =>
    have lhsGrow := nodeFree_expression ctx (depth+1) lhs
    have rhsGrow := nodeFree_expression ctx (depth+1) rhs
  case' boolNot arg =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  case' cast width sign arg =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  case' inRange sign arg lo hi =>
    have argGrow := nodeFree_expression ctx (depth+1) arg
  all_goals rewrite [expression.eq_def]
  all_goals dsimp only
  all_goals repeat' first
    | contradiction
    | assumption
    | exact nodeFree_pure _
    | exact nodeFree_ins _
    | exact nodeFree_emit _
    | exact nodeFree_fresh
    | exact nodeFree_constant _ _
    | exact nodeFree_move _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_normalize _ _
    | exact nodeFree_signed _ _ _
    | exact nodeFree_readHome _ _ _ _
    | exact nodeFree_bufferPart _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_bind
    | (intro)
    | split

termination_by structural expr

theorem nodeFree_spill (frame : FunctionFrame) (load : Bool) : NodeFree (spill frame load) := by
  unfold spill
  apply nodeFree_bind _ _ ?_ (fun _ => nodeFree_pure _)
  apply nodeFree_forIn
  intro home init
  split
  · exact nodeFree_bind _ _ (nodeFree_slot _ _ _ _) (fun _ => nodeFree_pure _)
  · exact nodeFree_pure _

theorem nodeFree_fieldAddress (ctx : S4Homes.Context) (buffer : Name) (layout : Layout) (field : Field) :
    NodeFree (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  repeat' first
    | exact nodeFree_pure _
    | exact nodeFree_ins _
    | exact nodeFree_constant _ _
    | exact nodeFree_add _ _ _
    | exact nodeFree_bufferPart _ _ _ _
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_prepareArgument (ctx : S4Homes.Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    NodeFree (prepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> rewrite [prepareArgument]
  all_goals try { dsimp only }
  all_goals repeat' first
    | contradiction
    | exact nodeFree_pure _
    | exact nodeFree_expression _ _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_homePointer _ _ _
    | exact nodeFree_bufferPart _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_forIn
    | apply nodeFree_bind
    | (intro)
    | split

theorem nodeFree_call (ctx : S4Homes.Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) :
    NodeFree (call ctx path continuation dst name args) := by
  unfold call
  repeat' first
    | contradiction
    | exact nodeFree_pure _
    | exact nodeFree_emit _
    | exact nodeFree_fresh
    | exact nodeFree_mark _
    | exact nodeFree_modify _ (by intro s; rfl)
    | exact nodeFree_spill _ _
    | exact nodeFree_prepareArgument _ _ _ _
    | exact nodeFree_slot _ _ _ _
    | exact nodeFree_writeHome _ _ _ _
    | exact nodeFree_throw _
    | exact nodeFree_lift _
    | apply nodeFree_forIn
    | apply nodeFree_bind
    | (intro)
    | split


#print axioms nodeFree_expression
#print axioms nodeFree_call
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
