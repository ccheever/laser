import S4Homes.R4.SyntaxModular

/-!
[observed] Adapted from S3's `Simulation/Boundary/ExpressionScope.lean`.
[inferred] Transport its syntax argument to the actual S4 builder; S3's
certificate accumulator is a distinct type from the allocator accumulator.
-- @ref LLP 0002.003#118-s4-the-route — extract syntax from configured compilation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def branchTarget : Item → Option Label
  | .branch _ target | .branchCond _ target | .compareBranch _ _ _ target | .adr _ target => some target
  | _ => none

def ClosedItems (allowed : List Label) (items : List Item) : Prop :=
  ∀ item ∈ items, ∀ target, branchTarget item = some target →
    target ∈ allowed ∨ .label target ∈ items

def Internal (allowed : List Label) (action : Build α) : Prop :=
  ∀ s value t, action.run s = .ok (value,t) →
    ∃ items, t.items = items ++ s.items ∧ ClosedItems allowed items

theorem closedItems_append (allowed : List Label) (xs ys : List Item)
    (hx : ClosedItems allowed xs) (hy : ClosedItems allowed ys) : ClosedItems allowed (xs++ys) := by
  intro item hm target ht
  rcases List.mem_append.mp hm with hm | hm
  · exact (hx item hm target ht).imp_right (List.mem_append_left ys)
  · exact (hy item hm target ht).imp_right (List.mem_append_right xs)

theorem internal_pure (allowed : List Label) (value : α) : Internal allowed (pure value) := by
  intro s v t h
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
  exact ⟨[],rfl,by intro item hm; simp at hm⟩

theorem internal_lift (allowed : List Label) (action : LowerM α) :
    Internal allowed (monadLift action : Build α) := by
  intro s v t h
  cases action with
  | error e => contradiction
  | ok value =>
    obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
    exact ⟨[],rfl,by intro item hm; simp at hm⟩

theorem internal_bind (allowed : List Label) (action : Build α) (next : α → Build β)
    (ha : Internal allowed action) (hn : ∀ value, Internal allowed (next value)) :
    Internal allowed (action >>= next) := by
  intro s value t h
  obtain ⟨v,middle,hm,ht⟩ := bind_run_success action next s t value h
  obtain ⟨xs,hxs,hcx⟩ := ha s v middle hm
  obtain ⟨ys,hys,hcy⟩ := hn v middle value t ht
  exact ⟨ys++xs,by rw [hys,hxs,List.append_assoc],closedItems_append allowed ys xs hcy hcx⟩

theorem internal_emit (allowed : List Label) (item : Item)
    (ht : ∀ target, branchTarget item = some target → target ∈ allowed) : Internal allowed (emit item) := by
  intro s v t h
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
  refine ⟨[item],rfl,?_⟩
  intro actual hm target hg
  have he := List.mem_singleton.mp hm
  subst actual
  exact Or.inl (ht target hg)

theorem internal_ins (allowed : List Label) (i : Arm64.Instr) : Internal allowed (ins i) :=
  internal_emit _ _ (by intro target h; contradiction)

theorem internal_mark (allowed : List Label) (label : Label) : Internal allowed (mark label) :=
  internal_emit _ _ (by intro target h; contradiction)

theorem internal_fresh (allowed : List Label) : Internal allowed freshLabel := by
  intro s v t h
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj (Except.ok.inj h)
  exact ⟨[],rfl,by intro item hm; simp at hm⟩

theorem internal_throw (allowed : List Label) (e : CompileError) : Internal allowed (throw e : Build α) := by
  intro s v t h
  contradiction

theorem internal_forIn (allowed : List Label) (xs : List α) (init : β)
    (f : α → β → Build (ForInStep β)) (hf : ∀ a b, Internal allowed (f a b)) :
    Internal allowed (forIn xs init f) := by
  induction xs generalizing init with
  | nil => exact internal_pure _ _
  | cons a xs ih =>
    rw [List.forIn_cons]
    apply internal_bind _ _ _ (hf a init)
    intro step
    cases step with
    | done value => exact internal_pure _ _
    | yield value => exact ih value

theorem internal_scope (allowed : List Label) (label : Label) (before after : Build Unit)
    (hb : Internal (label::allowed) before) (ha : Internal allowed after) :
    Internal allowed (do before; mark label; after) := by
  intro s value t h
  obtain ⟨unit,middle,hm,ht⟩ := bind_run_success before _ s t value h
  cases unit
  obtain ⟨xs,hxs,hcx⟩ := hb s () middle hm
  obtain ⟨ys,hys,hcy⟩ := ha {middle with items := .label label::middle.items} value t ht
  refine ⟨ys++(.label label::xs),?_,?_⟩
  · rw [hys,hxs]
    simp only [List.append_assoc,List.cons_append]
  · intro item hi target hg
    simp only [List.mem_append,List.mem_cons] at hi
    rcases hi with hi | (rfl | hi)
    · exact (hcy item hi target hg).imp_right (List.mem_append_left _)
    · contradiction
    · rcases hcx item hi target hg with ht | ht
      · rcases List.mem_cons.mp ht with rfl | ht
        · exact Or.inr (List.mem_append_right _ (by simp))
        · exact Or.inl ht
      · exact Or.inr (List.mem_append_right _ (by simp [ht]))

attribute [local irreducible] Internal StateT.bind StateT.pure StateT.lift expression
theorem internal_constant (allowed : List Label) (dst : Arm64.Reg) (v : Addr) : Internal allowed (constant dst v) := by
  unfold constant
  apply internal_bind _ _ _ (internal_ins _ _)
  intro _
  apply internal_bind _ _ _ ?_ (fun _ => internal_pure _ _)
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply internal_forIn
  intro k b
  split
  · exact internal_bind _ _ _ (internal_ins _ _) (fun _ => internal_pure _ _)
  · exact internal_pure _ _

theorem internal_move (allowed : List Label) (dst src : Arm64.Reg) : Internal allowed (move dst src) := internal_ins _ _
theorem internal_add (allowed : List Label) (dst lhs rhs : Arm64.Reg) : Internal allowed (addReg dst lhs rhs) := internal_ins _ _

theorem internal_memoryAt (allowed : List Label) (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg) (offset : Nat) :
    Internal allowed (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact internal_ins _ _
  · exact internal_bind _ _ _ (internal_constant _ _ _) (fun _ =>
      internal_bind _ _ _ (internal_add _ _ _ _) (fun _ => internal_ins _ _))

theorem internal_slot (allowed : List Label) (load : Bool) (reg : Arm64.Reg) (frame : FunctionFrame) (off : Nat) :
    Internal allowed (slot load reg frame off) := internal_memoryAt _ _ _ _ _ _

theorem internal_normalize (allowed : List Label) (reg : Arm64.Reg) (ty : Ty) : Internal allowed (normalize reg ty) := by
  unfold normalize
  split
  · exact internal_ins _ _
  · exact internal_pure _ _

theorem internal_signed (allowed : List Label) (reg : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    Internal allowed (signedExtend reg ty sign) := by
  unfold signedExtend
  split
  · exact internal_ins _ _
  · exact internal_pure _ _

theorem internal_readHome (allowed : List Label) (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (dst : Arm64.Reg) :
    Internal allowed (readHome options frame h dst) := by
  unfold readHome
  repeat' first
    | exact internal_pure _ _
    | exact internal_move _ _ _
    | exact internal_memoryAt _ _ _ _ _ _
    | exact internal_slot _ _ _ _ _
    | exact internal_throw _ _
    | exact internal_lift _ _
    | apply internal_bind _
    | (intro)
    | split

theorem internal_writeHome (allowed : List Label) (options : LoweringOptions) (frame : FunctionFrame) (h : Home) (src : Arm64.Reg) :
    Internal allowed (writeHome options frame h src) := by
  unfold writeHome
  repeat' first
    | exact internal_pure _ _
    | exact internal_move _ _ _
    | exact internal_memoryAt _ _ _ _ _ _
    | exact internal_slot _ _ _ _ _
    | exact internal_throw _ _
    | exact internal_lift _ _
    | apply internal_bind _
    | (intro)
    | split

theorem internal_bufferPart (allowed : List Label) (ctx : S4Homes.Context) (buffer : Name) (dst : Arm64.Reg) :
    Internal allowed (bufferPart ctx buffer true dst) := by
  unfold bufferPart
  repeat' first
    | exact internal_pure _ _
    | exact internal_emit _ _ (by intro target h; contradiction)
    | exact internal_constant _ _ _
    | exact internal_slot _ _ _ _ _
    | exact internal_throw _ _
    | exact internal_lift _ _
    | apply internal_bind _
    | (intro)
    | split

theorem internal_short (allowed : List Label) (ctx : S4Homes.Context) (depth : Nat) (lhs rhs : Expr)
    (nonzero : Bool) (hl : ∀ allowed, Internal allowed (expression ctx depth lhs))
    (hr : ∀ allowed, Internal allowed (expression ctx depth rhs)) :
    Internal allowed (do
      let label ← freshLabel
      expression ctx depth lhs
      emit (.compareBranch .x64 nonzero 0 label)
      expression ctx depth rhs
      mark label) := by
  apply internal_bind _ _ _ (internal_fresh _)
  intro label
  have h := internal_scope allowed label
    (do expression ctx depth lhs
        emit (.compareBranch .x64 nonzero 0 label)
        expression ctx depth rhs) (pure ())
    (internal_bind _ _ _ (hl _) (fun _ =>
      internal_bind _ _ _ (internal_emit _ _ (by intro target ht; cases ht; simp [branchTarget]))
        (fun _ => hr _))) (internal_pure _ _)
  simpa only [bind_assoc,pure_bind,then_pure_unit] using h

theorem internal_rangeTail (allowed : List Label) (sign : Signedness)
    (lo hi domainLo domainHi : Int) :
    Internal allowed (do
      let failed ← freshLabel
      let doneLabel ← freshLabel
      if domainLo < lo then
        constant 1 (BitVec.ofInt 64 lo)
        compare 0 1
        emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
      if hi < domainHi then
        constant 1 (BitVec.ofInt 64 hi)
        compare 0 1
        emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
      constant 0 1
      emit (.branch false doneLabel)
      mark failed
      constant 0 0
      mark doneLabel) := by
  apply internal_bind _ _ _ (internal_fresh _)
  intro failed
  apply internal_bind _ _ _ (internal_fresh _)
  intro doneLabel
  let before : Build Unit := do
    if domainLo < lo then
      constant 1 (BitVec.ofInt 64 lo)
      compare 0 1
      emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
    if hi < domainHi then
      constant 1 (BitVec.ofInt 64 hi)
      compare 0 1
      emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
    constant 0 1
    emit (.branch false doneLabel)
  have hb : Internal (failed::doneLabel::allowed) before := by
    unfold before S4Homes.compare
    repeat' first
      | exact internal_pure _ _
      | exact internal_constant _ _ _
      | exact internal_ins _ _
      | exact internal_emit _ _ (by intro target ht; cases ht; simp [branchTarget])
      | apply internal_bind
      | (intro)
      | split
  have h := internal_scope allowed doneLabel
    (do before; mark failed; constant 0 0) (pure ())
    (internal_scope (doneLabel::allowed) failed before (constant 0 0) hb (internal_constant _ _ _))
    (internal_pure _ _)
  by_cases hlo : domainLo < lo <;> by_cases hhi : hi < domainHi <;>
    simpa only [before,hlo,hhi,ite_true,ite_false,bind_assoc,pure_bind,then_pure_unit] using h

set_option maxHeartbeats 1000000 in
theorem internal_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) (allowed : List Label) :
    Internal allowed (expression ctx depth expr) := by
  cases expr
  case' lit value => cases value
  case' unary op sign arg => have argScope := internal_expression ctx (depth+1) arg
  case' binary op sign lhs rhs =>
    have lhsScope := internal_expression ctx (depth+1) lhs
    have rhsScope := internal_expression ctx (depth+1) rhs
  case' andThen lhs rhs =>
    have lhsScope := internal_expression ctx (depth+1) lhs
    have rhsScope := internal_expression ctx (depth+1) rhs
  case' orElse lhs rhs =>
    have lhsScope := internal_expression ctx (depth+1) lhs
    have rhsScope := internal_expression ctx (depth+1) rhs
  case' boolNot arg => have argScope := internal_expression ctx (depth+1) arg
  case' cast width sign arg => have argScope := internal_expression ctx (depth+1) arg
  case' inRange sign arg lo hi => have argScope := internal_expression ctx (depth+1) arg
  all_goals rewrite [expression.eq_def]
  all_goals dsimp only
  all_goals repeat' first
    | contradiction
    | exact argScope _
    | exact lhsScope _
    | exact rhsScope _
    | exact internal_short _ _ _ _ _ _ lhsScope rhsScope
    | exact internal_rangeTail _ _ _ _ _ _
    | exact internal_pure _ _
    | exact internal_ins _ _
    | exact internal_constant _ _ _
    | exact internal_move _ _ _
    | exact internal_slot _ _ _ _ _
    | exact internal_normalize _ _ _
    | exact internal_signed _ _ _ _
    | exact internal_readHome _ _ _ _ _
    | exact internal_bufferPart _ _ _ _
    | exact internal_throw _ _
    | exact internal_lift _ _
    | apply internal_bind
    | (intro)
    | split
termination_by structural expr

#print axioms internal_expression
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
