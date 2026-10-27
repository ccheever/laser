import SInline.RootCode
import SInline.RootPath
import SInline.CallerDeclarations

-- [inferred] Reuses V2 scalar certificates through the generic declaration extension.
-- @ref LLP 0002.003#118-s4-the-route — lift the literal initialization certificates to real prefixes ending at its first outer header.
namespace SInline.RootInitial
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory
open InitialScalar
open RootCode (outer eof)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem assertions_exec (a : EntryInput) (small : a.n ≤ 16777214)
    (capacity : 2*a.n+1 ≤ a.tokenCapacity) (capSmall : a.tokenCapacity < 2^53) :
    Symbolic.exec inlineRoot.locals (inlineRoot.params.flatMap paramNames) (RootSplit.Init.lengths a)
      (RootSplit.Init.env a) first = .ok (assertEnv a,none) := by
  rw [root_params]
  exact ExtendLocals.core_pure _ _ CallerDeclarations.root _ _ _ _ _ _
    (InitialAssertions.assertions_exec small capacity capSmall)

theorem counter_exec (a : EntryInput) :
    Symbolic.exec inlineRoot.locals (inlineRoot.params.flatMap paramNames) (RootSplit.Init.lengths a)
      (assertEnv a) second = .ok (resultEnv a,none) := by
  rw [root_params]
  exact ExtendLocals.core_pure _ _ CallerDeclarations.root _ _ _ _ _ _ (InitialScalar.counter_exec a)

theorem stores_exec (a : EntryInput) (s : State) :
    Hoare.Symbolic.execTracked (Hoare.storeAtom (RootSplit.Init.levelLookup a) (RootSplit.Init.lengths a))
      inlineRoot.locals (inlineRoot.params.flatMap paramNames) (RootSplit.Init.lengths a)
      (resultEnv a,s) stores = .ok ((resultEnv a,RootSplit.Init.model a s),none) := rfl

theorem consumed_exec (a : EntryInput) :
    Symbolic.exec inlineRoot.locals (inlineRoot.params.flatMap paramNames) (RootSplit.Init.lengths a)
      (resultEnv a) consumed = .ok (headerEnv a,none) := by
  rw [root_params]
  exact ExtendLocals.core_pure _ _ CallerDeclarations.root _ _ _ _ _ _ (InitialScalar.consumed_exec a)

private theorem split_seq (todo : c.todo = .stmt (.seq l r) :: rest) :
    Nonempty (RootPath.Prefix allowed c {c with todo := .stmt l :: .stmt r :: rest}) := by
  have next : step inlineProgram c = .next {c with todo := .stmt l :: .stmt r :: rest} := by
    simpa only [← todo] using step_seq inlineProgram {c with todo := rest} l r
  exact ⟨⟨1,.single next,.refl _ _⟩⟩

private theorem pure_block (a : EntryInput) (c : Config) (stmt : Stmt)
    (environment finalEnv : Symbolic.Env) (live : LiveFrame inlineRoot c)
    (reads : Symbolic.Agrees c.frame c.state environment)
    (lengths : ∀ name, Symbolic.Sound (RootSplit.Init.lengths a name) (eval c.frame c.state (.len name)))
    (executed : Symbolic.exec inlineRoot.locals (inlineRoot.params.flatMap paramNames)
      (RootSplit.Init.lengths a) environment stmt = .ok (finalEnv,none))
    (todo : c.todo = .stmt stmt :: rest) :
    ∃ t, Nonempty (RootPath.Prefix (rootWrites a) c t) ∧ LiveFrame inlineRoot t ∧ t.frame = c.frame ∧
      Symbolic.Agrees t.frame t.state finalEnv ∧ t.todo = rest ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧ t.state.accesses = c.state.accesses := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,localEffect,agree⟩ := Symbolic.exec_sound inlineProgram a stmt d
    live.shape live.distinct reads lengths executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have tail : t.todo = rest := by cases checked.segment <;> assumption
  have path : Steps inlineProgram checked.count c t := (Split.restore_todo todo) ▸ checked.segment.path
  exact ⟨t,⟨⟨checked.count,path,CallLockstep.quiet localEffect.2.1 localEffect.2.2.1 localEffect.2.2.2.1⟩⟩,
    live.local frame callers localEffect,frame,agree,tail,localEffect.2.1,localEffect.2.2.1,localEffect.2.2.2.1⟩

private theorem store_block (a : EntryInput) (c : Config) (live : LiveFrame inlineRoot c)
    (reads : Symbolic.Agrees c.frame c.state (resultEnv a))
    (lengths : ∀ name, Symbolic.Sound (RootSplit.Init.lengths a name) (eval c.frame c.state (.len name)))
    (lookup : Hoare.StoreLookupSound inlineProgram a c.frame (RootSplit.Init.levelLookup a))
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (todo : c.todo = .stmt stores :: rest) :
    ∃ t, Nonempty (RootPath.Prefix (rootWrites a) c t) ∧ LiveFrame inlineRoot t ∧ t.frame = c.frame ∧
      Symbolic.Agrees t.frame t.state (resultEnv a) ∧ t.todo = rest ∧
      t.state.mem = (RootSplit.Init.model a c.state).mem ∧
      t.state.initialized = (RootSplit.Init.model a c.state).initialized ∧
      t.state.accesses = (RootSplit.Init.model a c.state).accesses := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,rel,agree⟩ := Hoare.execStores_sound (env := (resultEnv a,c.state)) inlineProgram a d
    (RootSplit.Init.levelLookup a) lookup d live.shape live.distinct reads
    (Hoare.storeRelation_refl d _) lengths (stores_exec a c.state)
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have tail : t.todo = rest := by cases checked.segment <;> assumption
  have localEffect : LocalEffect c.frame (inlineRoot.params.flatMap paramNames) c.state
      {t.state with mem := c.state.mem,initialized := c.state.initialized,accesses := c.state.accesses} := by
    simpa only [Hoare.LocalEffect,LocalEffect,rel.1] using rel.2.1
  have sanitized : LiveFrame inlineRoot {t with state :=
      {t.state with mem := c.state.mem,initialized := c.state.initialized,accesses := c.state.accesses}} :=
    live.local frame callers localEffect
  have counter : t.state.nextCell = c.state.nextCell := localEffect.1
  have metadata : LiveFrame inlineRoot t :=
    live.after frame callers (Nat.le_of_eq counter.symm) sanitized.fresh
  have bytes : Hoare.ByteEffect (rootWrites a) c.state t.state := by
    simpa only [Hoare.ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using
      (RootSplit.Init.model_effect (s := c.state) nowrap)
  have path : Steps inlineProgram checked.count c t := (Split.restore_todo todo) ▸ checked.segment.path
  exact ⟨t,⟨⟨checked.count,path,bytes⟩⟩,metadata,frame,agree,tail,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2⟩

theorem body_shape : inlineRoot.body = .seq first (.seq second (.seq stores
    (.seq (.seq consumed (.seq RootCode.outer RootCode.eof)) Return.setup))) := RootCode.body_shape

/-- All initialization statements are executed, including every assertion and
the two Level[0] stores. The first loop condition has not been executed yet. -/
theorem initialized (a : EntryInput) (d : Config) (live : LiveFrame inlineRoot d)
    (reads : Symbolic.Agrees d.frame d.state (RootSplit.Init.env a))
    (lengths : ∀ name, Symbolic.Sound (RootSplit.Init.lengths a name) (eval d.frame d.state (.len name)))
    (lookup : Hoare.StoreLookupSound inlineProgram a d.frame (RootSplit.Init.levelLookup a))
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64)
    (small : a.n ≤ 16777214) (capacity : 2*a.n+1 ≤ a.tokenCapacity) (capSmall : a.tokenCapacity < 2^53)
    (todo : d.todo = [.stmt inlineRoot.body]) :
    ∃ t, Nonempty (RootPath.Prefix (rootWrites a) d t) ∧ LiveFrame inlineRoot t ∧ t.frame = d.frame ∧
      Symbolic.Agrees t.frame t.state (headerEnv a) ∧ t.todo = RootCode.headTasks none ∧
      t.state.mem = (RootSplit.Init.model a d.state).mem ∧
      t.state.initialized = (RootSplit.Init.model a d.state).initialized := by
  let afterStores : Stmt := .seq (.seq consumed (.seq RootCode.outer RootCode.eof)) Return.setup
  let r1 : Stmt := .seq second (.seq stores afterStores)
  let d0 := {d with todo := [.stmt first,.stmt r1]}
  obtain ⟨p0⟩ : Nonempty (RootPath.Prefix (rootWrites a) d d0) :=
    split_seq (todo.trans (congrArg (fun stmt : Stmt => [Task.stmt stmt]) body_shape))
  obtain ⟨c1,⟨p1⟩,l1,f1,e1,t1,m1,i1,_⟩ := pure_block a d0 first _ _ (Split.live_todo live _) reads lengths
    (assertions_exec a small capacity capSmall) rfl
  let r2 : Stmt := .seq stores afterStores
  let d1 := {c1 with todo := [.stmt second,.stmt r2]}
  obtain ⟨q1⟩ : Nonempty (RootPath.Prefix (rootWrites a) c1 d1) := split_seq t1
  obtain ⟨c2,⟨p2⟩,l2,f2,e2,t2,m2,i2,_⟩ := pure_block a d1 second _ _ (Split.live_todo l1 _) e1
    (by simpa only [d1,d0,eval,f1] using lengths) (counter_exec a) rfl
  let d2 := {c2 with todo := [.stmt stores,.stmt afterStores]}
  obtain ⟨q2⟩ : Nonempty (RootPath.Prefix (rootWrites a) c2 d2) := split_seq t2
  obtain ⟨c3,⟨p3⟩,l3,f3,e3,t3,m3,i3,_⟩ := store_block a d2 (Split.live_todo l2 _) e2
    (by simpa only [d2,d1,d0,eval,f2,f1] using lengths)
    (by simpa only [d2,d1,d0,f2,f1] using lookup) nowrap rfl
  let r3 : Stmt := .seq RootCode.outer RootCode.eof
  let d3 := {c3 with todo := [.stmt (.seq consumed r3),.stmt Return.setup]}
  obtain ⟨q3⟩ : Nonempty (RootPath.Prefix (rootWrites a) c3 d3) := split_seq t3
  let d4 := {c3 with todo := [.stmt consumed,.stmt r3,.stmt Return.setup]}
  obtain ⟨q4⟩ : Nonempty (RootPath.Prefix (rootWrites a) d3 d4) := split_seq rfl
  obtain ⟨c4,⟨p4⟩,l4,f4,e4,t4,m4,i4,_⟩ := pure_block a d4 consumed _ _ (Split.live_todo l3 _) e3
    (by simpa only [d4,d2,d1,d0,eval,f3,f2,f1] using lengths) (consumed_exec a) rfl
  let d5 := {c4 with todo := [.stmt RootCode.outer,.stmt RootCode.eof,.stmt Return.setup]}
  obtain ⟨q5⟩ : Nonempty (RootPath.Prefix (rootWrites a) c4 d5) := split_seq t4
  let t := {c4 with todo := RootCode.headTasks none}
  have next : step inlineProgram d5 = .next t := by
    dsimp only [d5,t]
    rw [RootCode.outer_shape]
    rfl
  let q6 : RootPath.Prefix (rootWrites a) d5 t := ⟨1,.single next,.refl _ _⟩
  let path := p0.trans (p1.trans (q1.trans (p2.trans (q2.trans
    (p3.trans (q3.trans (q4.trans (p4.trans (q5.trans q6)))))))))
  refine ⟨t,⟨path⟩,Split.live_todo l4 _,f4.trans (f3.trans (f2.trans f1)),e4,rfl,?_,?_⟩
  · change c4.state.mem = _
    rw [m4]
    change c3.state.mem = _
    rw [m3]
    change (RootSplit.Init.model a c2.state).mem = _
    have before : c2.state.mem = d.state.mem := m2.trans m1
    simp only [RootSplit.Init.model,Hoare.storedState,recordAccess,State.markInitialized,before]
  · change c4.state.initialized = _
    rw [i4]
    change c3.state.initialized = _
    rw [i3]
    change (RootSplit.Init.model a c2.state).initialized = _
    have before : c2.state.initialized = d.state.initialized := i2.trans i1
    simp only [RootSplit.Init.model,Hoare.storedState,recordAccess,State.markInitialized,before]

#print axioms initialized
end SInline.RootInitial
