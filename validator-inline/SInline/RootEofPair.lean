import SInline.RootInlineEmit
import SInline.RootRead
import S4Shape.V2.RootMemory.FrozenEmit
import S4Shape.V2.RootMemory.SuppressedEof
import S4Shape.EmitModels

-- @ref LLP 0002.003#118-s4-the-route — pair actual EOF scalar and emit prefixes without mapping suspended caller cells.
namespace SInline.RootEofPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.EmitProof S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit Sites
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

theorem inputs_variant (pair : Stages.StatePair a .eof c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (inputs : Inputs c (Eof.inputs a s count consumed)) : Inputs d (Eof.inputs a s count consumed) := by
  intro nv member
  have named : nv.1 ∈ Stages.coreNames := by
    simp only [Eof.inputs,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl) <;>
      simp [Stages.coreNames]
  exact ProjectionObservations.plain_reads _ _ _ nv.1 _
    ((pair.reads nv.1 named).symm.trans (inputs nv member))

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
  paired : Stages.StatePair a .eof c (Projection.config S4Shape.V2.shapeRoot.locals.length d)
  variantLive : LiveFrame inlineRoot d

theorem Pair.todo (h : Pair a s count consumed available c d) (tasksF tasksV : List Task) :
    Pair a s count consumed available {c with todo := tasksF} {d with todo := tasksV} :=
  ⟨h.buffers,Split.live_todo h.live _,h.callers,h.bounded,h.credit,h.inputs,
    AttributeStep.pair_todo h.paired _ _,Split.live_todo h.variantLive _⟩

 theorem pair_after (pair : Stages.StatePair a .eof c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (frameF : t.frame = c.frame) (frameV : u.frame = d.frame) (liveV : LiveFrame inlineRoot u)
    (callersV : u.callers = d.callers) (bytes : PublicEqual (Public a) t u)
    (inputsF : Inputs t (Eof.inputs a s count consumed)) (inputsV : Inputs u (Eof.inputs a s count consumed)) :
    Stages.StatePair a .eof t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  refine ⟨bytes,?_,Projection.root_live u liveV,callersV.trans pair.callers,?_,?_⟩
  · intro name member
    change t.frame.buffer name = u.frame.buffer name
    rw [frameF,frameV]; exact pair.buffers name member
  · intro name member
    exact (inputs_core inputsF inputsV name member).trans
      (Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals liveV.shape name
        (RootProjection.stage_names .eof name member)).symm
  · change distinct (u.frame.buffers.map (·.name)) = true
    rw [frameV]; exact pair.bufferDistinct

theorem scalar (a : EntryInput) (c d : Config) (s next : LexState) (count consumed available nextAvailable : Nat)
    (stmtF stmtV : Stmt) (envF envV outF outV : Symbolic.Env)
    (h : Pair a s count consumed available c d)
    (readsF : Inputs c envF) (readsV : Inputs d envV)
    (execF : Symbolic.exec LaserFragment.fn_935.locals Eof.scalarKeep Symbolic.noLengths envF stmtF = .ok (outF,none))
    (execV : Symbolic.exec S4Shape.V2.shapeRoot.locals Eof.scalarKeep Symbolic.noLengths envV stmtV = .ok (outV,none))
    (lookupF : ∀ nv ∈ Eof.inputs a next count consumed, Symbolic.read outF nv.1 = .ok nv.2)
    (lookupV : ∀ nv ∈ Eof.inputs a next count consumed, Symbolic.read outV nv.1 = .ok nv.2)
    (bounded : next.Bounded a) (credit : Credit a next.ntok nextAvailable)
    (todoF : c.todo = .stmt stmtF :: restF) (todoV : d.todo = .stmt stmtV :: restV) :
    ∃ t u, Nonempty (FrozenEmit.SourcePrefix (rootWrites a) c t) ∧
      Nonempty (RootPath.Prefix (rootWrites a) d u) ∧ Pair a next count consumed nextAvailable t u ∧
      Symbolic.Agrees t.frame t.state outF ∧ Symbolic.Agrees u.frame u.state outV ∧ t.todo = restF ∧ u.todo = restV := by
  obtain ⟨t,⟨frozen⟩,agreeF,tailF⟩ := ScalarLockstep.block lexerS3 a LaserFragment.fn_935 Eof.scalarKeep
    c stmtF envF outF h.live (agrees_of_inputs readsF) execF todoF
  have extended := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    Eof.scalarKeep Symbolic.noLengths stmtV envV outV none execV
  obtain ⟨u,⟨variant⟩,agreeV,tailV⟩ := ScalarLockstep.block inlineProgram a inlineRoot Eof.scalarKeep
    d stmtV envV outV h.variantLive (agrees_of_inputs readsV) extended todoV
  have inputsF := inputs_of_agrees agreeF lookupF
  have inputsV := inputs_of_agrees agreeV lookupV
  have before : PublicEqual (Public a) c d := h.paired.memory
  have bytes : PublicEqual (Public a) t u := by
    intro addr member
    have old := before addr member
    exact ⟨(congrFun frozen.effect.2.1 addr).trans (old.1.trans (congrFun variant.effect.2.1 addr).symm),
      (congrFun frozen.effect.2.2.1 addr).trans (old.2.trans (congrFun variant.effect.2.2.1 addr).symm)⟩
  refine ⟨t,u,⟨⟨frozen.count,frozen.path,CallLockstep.quiet frozen.effect.2.1 frozen.effect.2.2.1 frozen.effect.2.2.2.1⟩⟩,
    ⟨⟨variant.count,variant.path,CallLockstep.quiet variant.effect.2.1 variant.effect.2.2.1 variant.effect.2.2.2.1⟩⟩,?_,agreeF,agreeV,tailF,tailV⟩
  exact ⟨⟨context_of_same_bytes h.buffers.1 frozen.frame frozen.effect.2.1 frozen.effect.2.2.1,
      frozen.frame ▸ h.buffers.2⟩,frozen.live,frozen.callers.trans h.callers,bounded,credit,inputsF,
      pair_after h.paired frozen.frame variant.frame variant.live variant.callers bytes inputsF inputsV,variant.live⟩

theorem call (selected : Call) (cert : EmitCertificate selected) (argumentSyntax : EmitArguments selected cert)
    (owner : selected.caller = "lex_spans") (a : EntryInput) (c d : Config) (s : LexState) (count consumed available kind : Nat)
    (name0 name1 name2 name3 : Name) (site : Site)
    (h : Pair a s count consumed available c d) (enabled : s.nref = 0)
    (kindBound : kind ≤ 41) (space : 1 ≤ available)
    (arguments : Inputs c [(name0,u32 kind),(name1,u64 a.n),(name2,u64 a.n),(name3,u64 1)])
    (todoF : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local name0),.value (.local name1),
      .value (.local name2),.value (.local name3),.inout (LexState.names "s@5117")] site) :: restF)
    (value0 : eval d.frame d.state (valueArgument selected 0) = .ok (u32 kind))
    (value1 : eval d.frame d.state (valueArgument selected 1) = .ok (u64 a.n))
    (value2 : eval d.frame d.state (valueArgument selected 2) = .ok (u64 a.n))
    (value3 : eval d.frame d.state (valueArgument selected 3) = .ok (u64 1))
    (todoV : d.todo = .stmt selected.expanded :: restV) :
    ∃ t u, Nonempty (FrozenEmit.SourcePrefix (rootWrites a) c t) ∧
      Nonempty (RootPath.Prefix (rootWrites a) d u) ∧
      Pair a (Eof.emitted s 1) count consumed (available-1) t u ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      (∀ name ∈ S4Shape.V2.shapeRoot.locals.map (·.name), name ≠ "s@5117.ntok" → u.frame.read u.state name = d.frame.read d.state name) ∧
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
  have targetTokens : S4Shape.V2.EmitProof.VTokens a d := ⟨by
    rw [S4Shape.V2.input_contract_eq]
    exact contract_of_public (RootPhysical.root_source h.buffers) h.paired.memory,tokensV⟩
  have original := S4Shape.V2.EmitProof.token_lookup_v targetTokens
  have lookup : Hoare.StoreLookupSound inlineProgram a d.frame (Simple.tokenLookup a) :=
    ⟨original.address,original.allowed,original.immutable⟩
  obtain ⟨u,⟨checkedV⟩,effectV,⟨pathV⟩,liveV,frameV,callersV,tailV,stateV',keepV,memV,initV⟩ :=
    RootInlineEmit.call_resources selected cert argumentSyntax owner a d s kind a.n a.n 1 available h.variantLive
      lookup (S4Shape.V2.EmitProof.token_lengths_v targetTokens) (S4Shape.V2.EmitProof.token_nowrap_v targetTokens)
      bounds stateV value0 value1 value2 value3 todoV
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
    have declared : nv.1 ∈ S4Shape.V2.shapeRoot.locals.map (·.name) := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl <;> dsimp only <;> decide +kernel
    rw [keepV _ declared ne]
    exact allV nv (List.mem_append_right _ member)
  have bytes : PublicEqual (Public a) t u := by
    intro addr visible
    obtain ⟨memory,initialized⟩ := emit_models_agree a a c d s kind a.n a.n 1 rfl (show PublicEqual (Public a) c d from h.paired.memory) addr visible
    exact ⟨(congrFun memF addr).trans (memory.trans (congrFun memV addr).symm),
      (congrFun initF addr).trans (initialized.trans (congrFun initV addr).symm)⟩
  refine ⟨t,u,⟨⟨pathF.count,pathF.path,pathF.bytes.weaken larger⟩⟩,
    ⟨⟨pathV.count,pathV.path,pathV.bytes.weaken larger⟩⟩,?_,keepF,keepV,tailF,tailV⟩
  refine ⟨⟨context_of_immutable h.buffers.1 frameF effectF.2.2.2.2.2.1 immutable,frameF ▸ h.buffers.2⟩,
    liveF,callersF.trans h.callers,⟨by have := h.credit.1; have := h.credit.2; dsimp [Eof.emitted]; omega,h.bounded.2⟩,
    ⟨by have := h.credit.1; dsimp [Eof.emitted]; omega,h.credit.2⟩,inputsF,
    pair_after h.paired frameF frameV liveV callersV bytes inputsF inputsV,liveV⟩

#print axioms scalar
#print axioms call
end SInline.RootEofPair
