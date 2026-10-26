import S4Shape.V2.RootMemory.InitialEntry

-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — retain S3's initializer proof with its exact byte-model projections exposed.
namespace S4Shape.V2.RootMemory.SourceInitialization
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit RootSplit.Init
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem stores_path_model (live : LiveFrame fn c) (buf : RootBuffers a c)
    (agree : Symbolic.Agrees c.frame c.state (resultEnv a))
    (todo : c.todo = .stmt stores :: rest) :
    ∃ t, Path a c t ∧ LiveFrame fn t ∧ RootBuffers a t ∧
      Symbolic.Agrees t.frame t.state (storesEnv a) ∧ t.todo = rest ∧
      LevelPrefix t a.scratch 1 ∧ levelIndent t a.scratch 0 = 0 ∧
      t.state.mem = (model a c.state).mem ∧ t.state.initialized = (model a c.state).initialized := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,rel,agrees⟩ := Hoare.execStores_sound (env := (resultEnv a,c.state)) lexerS3 a d
    (levelLookup a) (level_lookup_sound buf) d live.shape live.distinct agree
    (Hoare.storeRelation_refl d _) (lengths_sound buf) (stores_run a c.state)
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have todo' : t.todo = rest := by cases checked.segment <;> assumption
  have nowrap := level_nowrap buf
  have effect := store_effect (Split.live_todo live rest) callers rel (model_effect nowrap)
  have path : Path a c t := by
    have path : Path a {d with todo := .stmt stores :: d.todo} t :=
      ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect⟩
    simpa only [d,Split.restore_todo todo] using path
  have buf' : RootBuffers a t :=
    ⟨context_of_immutable buf.1 frame effect.2.2.2.2.2.1 checked.immutable,
      by rw [frame]; exact buf.2⟩
  refine ⟨t,path,Split.live_after live path.effect,buf',agrees,todo',?_,?_,rel.2.2.1,rel.2.2.2.1⟩
  · intro i hi j hj
    have iz : i = 0 := by omega
    subst i
    change t.state.initialized (a.scratch+BitVec.ofNat 64 (16*0+j)) = true
    rw [rel.2.2.2.1]
    simpa only [Nat.mul_zero,Nat.zero_add] using model_initialized (s := c.state) nowrap j hj
  · change (t.state.mem.readLE (a.scratch+BitVec.ofNat 64 (16*0)) 8 : BitVec 64).toNat = 0
    rw [rel.2.2.1]
    change ((model a c.state).mem.readLE (a.scratch+0) 8 : BitVec 64).toNat = 0
    exact (congrArg (fun address : Addr => ((model a c.state).mem.readLE address 8 : BitVec 64).toNat)
      (BitVec.add_zero a.scratch)).trans (model_indent (s := c.state) nowrap)

theorem initialized_with_model (a : EntryInput) (m : Mem) (input : InputContract lexerS3 a m) :
    ∃ t, Path a (config a m) t ∧ LiveFrame fn t ∧ RootBuffers a t ∧ t.callers = [] ∧
      Inputs t (zero.values "s@5117" ++ [("count@5214",u64 1)]) ∧
      Inputs t [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] ∧
      LevelPrefix t a.scratch 1 ∧ levelIndent t a.scratch 0 = 0 ∧ t.todo = headTasks none ∧
      t.state.mem = (model a (config a m).state).mem ∧
      t.state.initialized = (model a (config a m).state).initialized := by
  let c := config a m
  have live0 : LiveFrame fn c := live a m
  have buf0 : RootBuffers a c := buffers input
  have agree0 : Symbolic.Agrees c.frame c.state (env a) := agrees_of_inputs (inputs a m)
  obtain ⟨mid,run1,run2⟩ := scalar_parts input.1 input.2.1 input.2.2.1
  let r1 : Stmt := .seq second (.seq stores afterStores)
  let d0 := {c with todo := [.stmt first,.stmt r1]}
  have p0 : Path a c d0 := unfold_seq live0 (by rfl)
  have l0 := Split.live_after live0 p0.effect
  have b0 : RootBuffers a d0 := buf0
  obtain ⟨c1,p1,l1,b1,e1,t1,mem1,init1⟩ := scalar_path l0 b0 agree0 run1 (c := d0) rfl
  let r2 : Stmt := .seq stores afterStores
  let d1 := {c1 with todo := [.stmt second,.stmt r2]}
  have q1 : Path a c1 d1 := unfold_seq l1 t1
  have ld1 := Split.live_after l1 q1.effect
  have bd1 : RootBuffers a d1 := b1
  obtain ⟨c2,p2,l2,b2,e2,t2,mem2,init2⟩ := scalar_path ld1 bd1 e1 run2 (c := d1) rfl
  let d2 := {c2 with todo := [.stmt stores,.stmt afterStores]}
  have q2 : Path a c2 d2 := unfold_seq l2 t2
  have ld2 := Split.live_after l2 q2.effect
  have bd2 : RootBuffers a d2 := b2
  obtain ⟨c3,p3,l3,b3,e3,t3,level,indent,mem3,init3⟩ := stores_path_model ld2 bd2 e2 (c := d2) rfl
  let r3 : Stmt := .seq outer eof
  let d3 := {c3 with todo := [.stmt (.seq consumed r3),.stmt returnSetup]}
  have q3 : Path a c3 d3 := unfold_seq l3 t3
  have ld3 := Split.live_after l3 q3.effect
  let d4 := {c3 with todo := [.stmt consumed,.stmt r3,.stmt returnSetup]}
  have q4 : Path a d3 d4 := unfold_seq ld3 rfl
  have ld4 := Split.live_after ld3 q4.effect
  have bd4 : RootBuffers a d4 := b3
  obtain ⟨c4,p4,l4,b4,e4,t4,mem4,init4⟩ :=
    scalar_path ld4 bd4 e3 (consumed_run a) (c := d4) rfl
  let d5 := {c4 with todo := [.stmt outer,.stmt eof,.stmt returnSetup]}
  have q5 : Path a c4 d5 := unfold_seq l4 t4
  have ld5 := Split.live_after l4 q5.effect
  let t := {c4 with todo := headTasks none}
  have q6 : Path a d5 t := Split.Path.todoStep a ld5 (by rfl)
  have path := p0.trans (p1.trans (q1.trans (p2.trans (q2.trans
    (p3.trans (q3.trans (q4.trans (p4.trans (q5.trans q6)))))))))
  have finalReads : Inputs t (zero.values "s@5117" ++ [("count@5214",u64 1)]) ∧
      Inputs t [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] :=
    header_reads e4
  refine ⟨t,path,Split.live_after live0 path.effect,b4,?_,finalReads.1,finalReads.2,?_,?_,rfl,?_,?_⟩
  · exact path.effect.2.1
  · change LevelPrefix c4 a.scratch 1
    simpa only [LevelPrefix,Initialized,init4] using level
  · change levelIndent c4 a.scratch 0 = 0
    simpa only [levelIndent,mem4] using indent

  · change c4.state.mem = (model a c.state).mem
    rw [mem4]
    change c3.state.mem = (model a c.state).mem
    rw [mem3]
    change (model a c2.state).mem = (model a c.state).mem
    have before : c2.state.mem = c.state.mem := mem2.trans mem1
    simp only [model,Hoare.storedState,recordAccess,State.markInitialized,before]
  · change c4.state.initialized = (model a c.state).initialized
    rw [init4]
    change c3.state.initialized = (model a c.state).initialized
    rw [init3]
    change (model a c2.state).initialized = (model a c.state).initialized
    have before : c2.state.initialized = c.state.initialized := init2.trans init1
    simp only [model,Hoare.storedState,recordAccess,State.markInitialized,before]

theorem header_with_model (a : EntryInput) (before : Config) (ready : RootEntry a before before) :
    ∃ h : RootSplit.Head, RootSplit.Path a before h.c ∧ RootSplit.HeaderInv a h ∧
      h.s = Init.zero ∧ h.count = 1 ∧ h.previous = none ∧
      h.c.state.mem = (Init.model a before.state).mem ∧
      h.c.state.initialized = (Init.model a before.state).initialized ∧
      Inputs h.c (Init.zero.values "s@5117" ++ [("count@5214",u64 1)]) ∧
      Inputs h.c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] := by
  rcases ready with ⟨_,m,input,entry⟩
  have canonical := Init.entry_config entry
  subst before
  obtain ⟨t,path,live,buffers,callers,reads,constants,levels,indent,todo,memory,initialized⟩ :=
    initialized_with_model a m input
  let h : Head := ⟨t,Init.zero,1,none⟩
  have bounded : Init.zero.Bounded a := by
    simp [Init.zero,LexState.Bounded]
  have tokens : TokenPrefix a t 0 := by
    refine ⟨Nat.zero_le _,?_,?_⟩
    · intro j hj; omega
    · intro i hi; omega
  have refusals : RefusalPrefix a t 0 := by
    refine ⟨by decide,?_,?_⟩
    · intro j hj; omega
    · intro i hi; omega
  have stack : IndentStack a t a.scratch 1 0 := by
    refine ⟨by decide,by decide,Nat.zero_le _,levels,indent,?_,?_,by decide⟩
    · intro i j hij hj; omega
    · change levelIndent t a.scratch 0 + 0 ≤ 0
      simp only [indent,Nat.add_zero,Nat.le_refl]
  have budget : RootBudget a Init.zero 1 := by
    refine ⟨Nat.zero_le _,by decide,?_,?_⟩
    · simp [Init.zero,pendingNewline]
    · exact ⟨by simp [Init.zero,pendingNewline],input.2.1⟩
  have root : RootInvariant a t Init.zero 1 :=
    ⟨buffers,bounded,by decide,by decide,by decide,by decide,reads,tokens,refusals,stack,budget⟩
  have reserve : RecoveryReserve Init.zero 1 := by intro _; decide
  refine ⟨h,path,?_,rfl,rfl,rfl,memory,initialized,reads,constants⟩
  exact ⟨root,reserve,live,callers,constants,todo,Or.inl rfl⟩

#print axioms initialized_with_model
#print axioms header_with_model
end S4Shape.V2.RootMemory.SourceInitialization
