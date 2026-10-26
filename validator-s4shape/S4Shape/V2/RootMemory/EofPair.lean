import S4Shape.V2.RootMemory.FrozenEmit
import S4Shape.V2.RootMemory.SuppressedEof
import S4Shape.EmitModels

-- @ref LLP 0002.003#118-s4-the-route — pair actual EOF scalar and emit prefixes without mapping suspended caller cells.
namespace S4Shape.V2.RootMemory.EofPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.EmitProof RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem input_names (a : EntryInput) (s : LexState) (count consumed : Nat) :
    (Eof.inputs a s count consumed).map (·.1) = Eof.keep := rfl

theorem core_names : ∀ name ∈ Stages.coreNames, name ∈ Eof.keep := by
  intro name member
  simp only [Stages.coreNames,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [Eof.keep,LexState.names]

theorem inputs_variant (pair : Stages.StatePair a .eof c d)
    (inputs : Inputs c (Eof.inputs a s count consumed)) : Inputs d (Eof.inputs a s count consumed) := by
  intro nv member
  have named : nv.1 ∈ Stages.coreNames := by
    simp only [Eof.inputs,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl) <;>
      simp [Stages.coreNames]
  rw [← pair.reads nv.1 named]
  exact inputs nv member

theorem inputs_core (left : Inputs c (Eof.inputs a s count consumed))
    (right : Inputs d (Eof.inputs a s count consumed)) :
    ∀ name ∈ Stages.coreNames, c.frame.read c.state name = d.frame.read d.state name := by
  intro name member
  have named := core_names name member
  rw [← input_names a s count consumed] at named
  obtain ⟨nv,member,equal⟩ := List.mem_map.mp named
  simpa only [equal] using (left nv member).trans (right nv member).symm

/-- EOF does not load mutable data. Only geometry, live scalar reads, byte
equality and the remaining token credit are needed between its concrete calls. -/
structure Pair (a : EntryInput) (s : LexState) (count consumed available : Nat) (c d : Config) : Prop where
  buffers : RootBuffers a c
  live : LiveFrame LaserFragment.fn_935 c
  callers : c.callers = []
  bounded : s.Bounded a
  credit : Credit a s.ntok available
  inputs : Inputs c (Eof.inputs a s count consumed)
  paired : Stages.StatePair a .eof c d

theorem Pair.todo (h : Pair a s count consumed available c d) (tasksF tasksV : List Task) :
    Pair a s count consumed available {c with todo := tasksF} {d with todo := tasksV} :=
  ⟨h.buffers,Split.live_todo h.live _,h.callers,h.bounded,h.credit,h.inputs,
    ⟨h.paired.memory,h.paired.buffers,Split.live_todo h.paired.live _,h.paired.callers,
      h.paired.reads,h.paired.bufferDistinct⟩⟩

theorem scalar (a : EntryInput) (c d : Config) (s next : LexState) (count consumed available nextAvailable : Nat)
    (stmtF stmtV : Stmt) (envF envV outF outV : Symbolic.Env)
    (h : Pair a s count consumed available c d)
    (readsF : Inputs c envF) (readsV : Inputs d envV)
    (execF : Symbolic.exec LaserFragment.fn_935.locals Eof.scalarKeep Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Symbolic.exec shapeRoot.locals Eof.scalarKeep Symbolic.noLengths envV stmtV = .ok (outV,none))
    (lookupF : ∀ nv ∈ Eof.inputs a next count consumed, Symbolic.read outF nv.1 = .ok nv.2)
    (lookupV : ∀ nv ∈ Eof.inputs a next count consumed, Symbolic.read outV nv.1 = .ok nv.2)
    (bounded : next.Bounded a) (credit : Credit a next.ntok nextAvailable)
    (todoF : c.todo = .stmt stmtF :: restF) (todoV : d.todo = .stmt stmtV :: restV) :
    ∃ t u, Nonempty (FrozenEmit.SourcePrefix (rootWrites a) c t) ∧
      Nonempty (ByteLockstep.Prefix (rootWrites a) d u) ∧ Pair a next count consumed nextAvailable t u ∧
      Symbolic.Agrees t.frame t.state outF ∧ Symbolic.Agrees u.frame u.state outV ∧ t.todo = restF ∧ u.todo = restV := by
  obtain ⟨t,⟨frozen⟩,agreeF,tailF⟩ := ScalarLockstep.block lexerS3 a LaserFragment.fn_935 Eof.scalarKeep
    c stmtF envF outF h.live (agrees_of_inputs readsF) execF todoF
  obtain ⟨u,⟨variant⟩,agreeV,tailV⟩ := ScalarLockstep.block shapeProgram a shapeRoot Eof.scalarKeep
    d stmtV envV outV h.paired.live (agrees_of_inputs readsV) execV todoV
  have inputsF := inputs_of_agrees agreeF lookupF
  have inputsV := inputs_of_agrees agreeV lookupV
  refine ⟨t,u,⟨⟨frozen.count,frozen.path,CallLockstep.quiet frozen.effect.2.1 frozen.effect.2.2.1 frozen.effect.2.2.2.1⟩⟩,
    ⟨variant.variant⟩,?_,agreeF,agreeV,tailF,tailV⟩
  refine ⟨⟨context_of_same_bytes h.buffers.1 frozen.frame frozen.effect.2.1 frozen.effect.2.2.1,
      frozen.frame ▸ h.buffers.2⟩,frozen.live,frozen.callers.trans h.callers,bounded,credit,inputsF,
      ⟨ScalarLockstep.public_equal h.paired.memory frozen variant,?_,variant.live,
        variant.callers.trans h.paired.callers,inputs_core inputsF inputsV,?_⟩⟩
  · intro name member
    rw [frozen.frame,variant.frame]
    exact h.paired.buffers name member
  · rw [variant.frame]
    exact h.paired.bufferDistinct

theorem call (a : EntryInput) (c d : Config) (s : LexState) (count consumed available kind : Nat)
    (name0 name1 name2 name3 : Name) (site : Site)
    (h : Pair a s count consumed available c d) (enabled : s.nref = 0)
    (kindBound : kind ≤ 41) (space : 1 ≤ available)
    (arguments : Inputs c [(name0,u32 kind),(name1,u64 a.n),(name2,u64 a.n),(name3,u64 1)])
    (todoF : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local name0),.value (.local name1),
      .value (.local name2),.value (.local name3),.inout (LexState.names "s@5117")] site) :: restF)
    (todoV : d.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.lit (u32 kind)),.value (.local "n@4773"),
      .value (.local "n@4773"),.value (.lit (u64 1)),.inout (LexState.names "s@5117")] site) :: restV) :
    ∃ t u, Nonempty (FrozenEmit.SourcePrefix (rootWrites a) c t) ∧
      Nonempty (ByteLockstep.Prefix (rootWrites a) d u) ∧
      Pair a (Eof.emitted s 1) count consumed (available-1) t u ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      (∀ name, name ≠ "s@5117.ntok" → u.frame.read u.state name = d.frame.read d.state name) ∧
      t.todo = restF ∧ u.todo = restV := by
  have used : (if s.nref = 0 then 1 else 0) = 1 := if_pos enabled
  have bounds : EmitBounds a s kind a.n a.n 1 available :=
    ⟨h.buffers.1.1.1,h.buffers.1.1.2.2.1,h.bounded,h.credit,kindBound,Nat.le_refl _,Nat.le_refl _,by omega,by omega,fun _ => space⟩
  have stateF : Inputs c (s.values "s@5117") := by
    intro nv member; exact h.inputs nv (List.mem_append_left _ member)
  have allV := inputs_variant h.paired h.inputs
  have stateV : Inputs d (s.values "s@5117") := by
    intro nv member; exact allV nv (List.mem_append_left _ member)
  have tokensV : d.frame.buffer "toks" = .ok (Simple.tokenBuffer a) :=
    (h.paired.buffers "toks" (by simp)).symm.trans (Eof.root_tokens h.buffers).2
  obtain ⟨t,⟨pathF⟩,liveF,frameF,callersF,tailF,stateF',keepF,effectF,immutable,memF,initF⟩ :=
    FrozenEmit.call a c s name0 name1 name2 name3 site kind a.n a.n 1 available h.live h.callers
      (Eof.root_tokens h.buffers) bounds stateF
      (arguments (name0,u32 kind) (by simp)) (arguments (name1,u64 a.n) (by simp))
      (arguments (name2,u64 a.n) (by simp)) (arguments (name3,u64 1) (by simp)) todoF
  have nRead := allV ("n@4773",u64 a.n) (by simp [Eof.inputs])
  have nSafe : ∃ roots, Showcase.FragmentV1.reads d.frame (.local "n@4773") = .ok roots ∧
      overlap roots [.region "toks"] = false := by
    obtain ⟨binding,lookup,decl⟩ := binding_of_decl h.paired.live.shape
      (show shapeRoot.locals.find? (·.name == "n@4773") = some ⟨"n@4773",.int .w64 .unsigned .size,"n@4773"⟩ from rfl)
    exact ⟨[.scalar binding.root],by simp [Showcase.FragmentV1.reads,lookup,Bind.bind,Except.bind,Pure.pure,Except.pure],rfl⟩
  obtain ⟨u,⟨pathV⟩,liveV,frameV,callersV,tailV,stateV',keepV,memV,initV⟩ :=
    DirectEmit.call a d s (.lit (u32 kind)) (.local "n@4773") (.local "n@4773") (.lit (u64 1)) site
      kind a.n a.n 1 available h.paired.live h.paired.callers tokensV h.paired.bufferDistinct
      h.buffers.1.1 bounds stateV rfl nRead nRead rfl ⟨[],rfl,rfl⟩ nSafe nSafe ⟨[],rfl,rfl⟩ todoV
  simp only [used] at stateF' stateV' effectF pathF pathV
  have larger : ∀ addr, TokenRange a s.ntok 1 addr → rootWrites a addr := by
    intro addr wrote
    apply Or.inl
    have room := h.credit.1
    simp only [TokenRange,ByteRange] at wrote ⊢
    omega
  have inputsF : Inputs t (Eof.inputs a (Eof.emitted s 1) count consumed) := by
    apply Inputs.join stateF'
    intro nv member
    have ne : nv.1 ≠ "s@5117.ntok" := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl <;> simp
    rw [keepF _ ne]
    exact h.inputs nv (List.mem_append_right _ member)
  have inputsV : Inputs u (Eof.inputs a (Eof.emitted s 1) count consumed) := by
    apply Inputs.join stateV'
    intro nv member
    have ne : nv.1 ≠ "s@5117.ntok" := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl <;> simp
    rw [keepV _ ne]
    exact allV nv (List.mem_append_right _ member)
  have bytes : PublicEqual (Public a) t u := by
    intro addr visible
    obtain ⟨memory,initialized⟩ := emit_models_agree a a c d s kind a.n a.n 1 rfl h.paired.memory addr visible
    exact ⟨(congrFun memF addr).trans (memory.trans (congrFun memV addr).symm),
      (congrFun initF addr).trans (initialized.trans (congrFun initV addr).symm)⟩
  refine ⟨t,u,⟨⟨pathF.count,pathF.path,pathF.bytes.weaken larger⟩⟩,
    ⟨⟨pathV.count,pathV.path,pathV.bytes.weaken larger⟩⟩,?_,keepF,keepV,tailF,tailV⟩
  refine ⟨⟨context_of_immutable h.buffers.1 frameF effectF.2.2.2.2.2.1 immutable,frameF ▸ h.buffers.2⟩,
    liveF,callersF.trans h.callers,⟨by have := h.credit.1; have := h.credit.2; dsimp [Eof.emitted]; omega,h.bounded.2⟩,
    ⟨by have := h.credit.1; dsimp [Eof.emitted]; omega,h.credit.2⟩,inputsF,
    ⟨bytes,?_,liveV,callersV.trans h.paired.callers,inputs_core inputsF inputsV,?_⟩⟩
  · intro name member
    rw [frameF,frameV]
    exact h.paired.buffers name member
  · rw [frameV]
    exact h.paired.bufferDistinct

#print axioms scalar
#print axioms call
end S4Shape.V2.RootMemory.EofPair
