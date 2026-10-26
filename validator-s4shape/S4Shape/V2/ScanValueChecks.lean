import S4Shape.V2.ScanValueMux
import Validator.Showcase.LexerCore.Rules.Atomic

-- @ref LLP 0002.003#118-s4-the-route — preserve the real guards and annotations when predicate preparation is flattened.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Precisely the check-only grammar produced by purePrep. -/
inductive CheckTree : Stmt → Prop where
  | skip : CheckTree .skip
  | guard : CheckTree (.guard e site code)
  | fact : CheckTree (.fact fact)
  | invariant : CheckTree (.invariant clause)
  | seq : CheckTree a → CheckTree b → CheckTree (.seq a b)
  | ite {prep : Stmt} {condition : Expr} {yes no : Stmt} :
      CheckTree prep → CheckTree yes → CheckTree no → CheckTree (.ite prep condition yes no)

inductive FlatChecks : Stmt → Prop where
  | skip : FlatChecks .skip
  | guard : FlatChecks (.guard e site code)
  | fact : FlatChecks (.fact fact)
  | invariant : FlatChecks (.invariant clause)
  | seq : FlatChecks a → FlatChecks b → FlatChecks (.seq a b)

/-- Successful propositions at one scalar snapshot. This is a proof predicate,
not another executable semantics; checked_flat below supplies actual IR paths. -/
def ChecksReady (f : Frame) (s : State) : Stmt → Prop
  | .skip => True
  | .guard e _ _ => eval f s e = .ok (.bool true)
  | .fact fact => eval f s fact.proposition = .ok (.bool true)
  | .invariant clause => eval f s clause.proposition = .ok (.bool true)
  | .seq a b => ChecksReady f s a ∧ ChecksReady f s b
  | .ite prep cond yes no => ChecksReady f s prep ∧
      ∃ flag : Bool, eval f s cond = .ok (.bool flag) ∧ (if flag then ChecksReady f s yes else ChecksReady f s no)
  | _ => False

theorem gate_flat (tree : CheckTree stmt) (path : Expr) :
    FlatChecks (Rewrite.gateChecks path stmt) := by
  induction tree generalizing path with
  | skip => exact .skip
  | guard => exact .guard
  | fact => exact .fact
  | invariant => exact .invariant
  | seq _ _ first second => exact .seq (first path) (second path)
  | ite _ _ _ prep yes no =>
    exact .seq (prep path) (.seq (yes _) (.seq (no _) .skip))

theorem gate_ready (tree : CheckTree stmt) (f : Frame) (s : State) (path : Expr)
    (flag : Bool) (test : eval f s path = .ok (.bool flag))
    (active : flag = true → ChecksReady f s stmt) :
    ChecksReady f s (Rewrite.gateChecks path stmt) := by
  induction tree generalizing path flag with
  | skip => trivial
  | guard => exact gated_proposition f s path _ flag test active
  | fact => exact gated_proposition f s path _ flag test active
  | invariant => exact gated_proposition f s path _ flag test active
  | seq _ _ first second =>
    exact ⟨first path flag test (fun h => (active h).1),
      second path flag test (fun h => (active h).2)⟩
  | @ite prep cond yes no _ _ _ ihp ihy ihn =>
    change ChecksReady f s (Rewrite.gateChecks path prep) ∧
      ChecksReady f s (Rewrite.gateChecks (.andThen path cond) yes) ∧
      ChecksReady f s (Rewrite.gateChecks (.andThen path (.boolNot cond)) no) ∧ True
    cases flag with
    | false =>
      have never : false = true → False := by intro h; cases h
      have yesPath : eval f s (.andThen path cond) = .ok (.bool false) := by
        simp [eval,test,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
      have noPath : eval f s (.andThen path (.boolNot cond)) = .ok (.bool false) := by
        simp [eval,test,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
      exact ⟨ihp path false test (fun h => (never h).elim),
        ihy _ false yesPath (fun h => (never h).elim),
        ihn _ false noPath (fun h => (never h).elim),trivial⟩
    | true =>
      obtain ⟨prepReady,choice,condition,selected⟩ := active rfl
      refine ⟨ihp path true test (fun _ => prepReady),?_,?_,trivial⟩
      · cases choice
        · apply ihy _ false
          · simp [eval,test,condition,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
          · intro impossible; cases impossible
        · apply ihy _ true
          · simp [eval,test,condition,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
          · intro _; exact selected
      · cases choice
        · apply ihn _ true
          · simp [eval,test,condition,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
          · intro _; exact selected
        · apply ihn _ false
          · simp [eval,test,condition,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
          · intro impossible; cases impossible

/-- Successful flat checks execute in the actual continuation machine and
retain the complete frame, state, access log and pending continuation. -/
theorem checked_flat (tree : FlatChecks stmt) (p : Program) (a : EntryInput)
    (c : Config) (ready : ChecksReady c.frame c.state stmt) :
    Checked p a stmt c .normal [] c := by
  induction tree generalizing c with
  | skip => exact checked_skip p a c
  | guard =>
    apply checked_guard p a c
    simp only [ChecksReady] at ready
    simp [evalBool,ready,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
  | fact =>
    apply checked_fact p a c
    simp only [ChecksReady] at ready
    simp [evalBool,ready,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
  | invariant =>
    apply checked_invariant p a c
    simp only [ChecksReady] at ready
    simp [evalBool,ready,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]
  | @seq left right _ _ ihl ihr =>
    exact checked_seq (ihl {c with todo := .stmt right :: c.todo} ready.1) (ihr c ready.2)

/-- Flattening check-only preparation preserves all actual checks, including
those guarded by an inactive path with uninitialized unselected expressions. -/
theorem gate_checks_replay (tree : CheckTree stmt) (p : Program) (a : EntryInput)
    (c : Config) (ready : ChecksReady c.frame c.state stmt) :
    Checked p a (Rewrite.gateChecks (.lit (.bool true)) stmt) c .normal [] c :=
  checked_flat (gate_flat tree _) p a c
    (gate_ready tree c.frame c.state _ true rfl (fun _ => ready))

/-- The producer's actual purePrep output is always in the check-only grammar.
This proof follows its recursion and does not evaluate string comparisons or
any concrete scan optimizer. -/
theorem purePrep_tree (types : List Local) (stmt : Stmt) (env : Rewrite.Env)
    (checks : Stmt) (resultEnv : Rewrite.Env)
    (result : Rewrite.purePrep types stmt env = some (checks,resultEnv)) : CheckTree checks := by
  induction stmt generalizing env checks resultEnv with
  | skip =>
    simp only [Rewrite.purePrep,Option.some.injEq,Prod.mk.injEq] at result
    obtain ⟨rfl,_⟩ := result
    exact .skip
  | assign name expression =>
    simp only [Rewrite.purePrep] at result
    split at result
    · contradiction
    · have shape := congrArg Prod.fst (Option.some.inj result)
      dsimp only at shape
      rw [←shape]
      exact .skip
  | guard expression site code =>
    have shape := congrArg Prod.fst (Option.some.inj result)
    dsimp only at shape
    rw [←shape]
    exact .guard
  | fact fact =>
    have shape := congrArg Prod.fst (Option.some.inj result)
    dsimp only at shape
    rw [←shape]
    exact .fact
  | invariant clause =>
    have shape := congrArg Prod.fst (Option.some.inj result)
    dsimp only at shape
    rw [←shape]
    exact .invariant
  | seq left right ihl ihr =>
    cases first : Rewrite.purePrep types left env with
    | none => simp [Rewrite.purePrep,first] at result
    | some pair =>
      obtain ⟨leftChecks,leftEnv⟩ := pair
      cases second : Rewrite.purePrep types right leftEnv with
      | none => simp [Rewrite.purePrep,first,second] at result
      | some pair =>
        obtain ⟨rightChecks,rightEnv⟩ := pair
        simp only [Rewrite.purePrep,first,second,Bind.bind,Option.bind,Pure.pure] at result
        have shape := congrArg Prod.fst (Option.some.inj result)
        dsimp only at shape
        rw [←shape]
        exact .seq (ihl env leftChecks leftEnv first) (ihr leftEnv rightChecks rightEnv second)
  | ite prep cond yes no ihp ihy ihn =>
    cases prepared : Rewrite.purePrep types prep env with
    | none => simp [Rewrite.purePrep,prepared] at result
    | some pair =>
      obtain ⟨prepChecks,prepEnv⟩ := pair
      cases yesResult : Rewrite.purePrep types yes prepEnv with
      | none => simp [Rewrite.purePrep,prepared,yesResult] at result
      | some pair =>
        obtain ⟨yesChecks,yesEnv⟩ := pair
        cases noResult : Rewrite.purePrep types no prepEnv with
        | none => simp [Rewrite.purePrep,prepared,yesResult,noResult] at result
        | some pair =>
          obtain ⟨noChecks,noEnv⟩ := pair
          simp only [Rewrite.purePrep,prepared,yesResult,noResult,
            Bind.bind,Option.bind,Pure.pure] at result
          have shape := congrArg Prod.fst (Option.some.inj result)
          dsimp only at shape
          rw [←shape]
          exact .ite (ihp env prepChecks prepEnv prepared)
            (ihy prepEnv yesChecks yesEnv yesResult) (ihn prepEnv noChecks noEnv noResult)
  | _ => simp [Rewrite.purePrep] at result

#print axioms gate_flat
#print axioms gate_ready
#print axioms checked_flat
#print axioms gate_checks_replay
#print axioms purePrep_tree
end S4Shape.V2.ScanValues
