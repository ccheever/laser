import SInline.RootInlineEmit
import SInline.RootTrace
import SInline.RootProjection
import S4Shape.V2.RootJoint.CallsEmitSource
import S4Shape.V2.RootJoint.DeclarationEmission
import S4Shape.V2.RootJoint.DedentCalls

-- @ref LLP 0002.003#118-s4-the-route — pair source and literal emit directly at any root stage while retaining checked prefixes and full caller effects.
namespace SInline.RootEmitPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.Structural S4Shape.EmitProof Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem clear_mutable {fn : Function} {c t : Config} {allowed : Addr → Prop} (params : fn.params.flatMap paramNames = ["n@4773","tok_cap@4807"])
    (effect : Effect fn c t allowed ["s@5117.ntok"]) : Effect fn c t allowed [] := by
  rcases effect with ⟨frame,callers,grows,fresh,bytes,init,cells,paramsKept,trace⟩
  refine ⟨frame,callers,grows,fresh,bytes,init,cells,?_,trace⟩
  intro name member _
  apply paramsKept name member
  rw [params] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl|rfl <;> decide

theorem call (selected : Call) (cert : EmitCertificate selected) (argumentSyntax : EmitArguments selected cert)
    (owner : selected.caller = "lex_spans") (a : EntryInput) (c d : Config) (s : LexState) (count : Nat)
    (current : Current a c s count) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d)
    (name0 name1 name2 name3 : Name) (site : Site)
    (kind begin finish col available : Nat) (bounds : EmitBounds a s kind begin finish col available)
    (stateV : Inputs d (s.values "s@5117"))
    (arguments : Inputs c [(name0,u32 kind),(name1,u64 begin),(name2,u64 finish),(name3,u64 col)])
    (eval0 : eval d.frame d.state (valueArgument selected 0) = .ok (u32 kind))
    (eval1 : eval d.frame d.state (valueArgument selected 1) = .ok (u64 begin))
    (eval2 : eval d.frame d.state (valueArgument selected 2) = .ok (u64 finish))
    (eval3 : eval d.frame d.state (valueArgument selected 3) = .ok (u64 col))
    (todoF : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local name0),.value (.local name1),
      .value (.local name2),.value (.local name3),.inout (LexState.names "s@5117")] site) :: restF)
    (todoV : d.todo = .stmt selected.expanded :: restV) :
    ∃ t u, RootSplit.Path a c t ∧
      RootTrace a inlineRoot (rootWrites a) [] d u ∧ Current a t (Structural.emitted s) count ∧
      Stages.StatePair a stage t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ∧
      Effect inlineRoot d u (rootWrites a) ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      (∀ name ∈ S4Shape.V2.shapeRoot.locals.map (·.name), name ≠ "s@5117.ntok" → u.frame.read u.state name = d.frame.read d.state name) ∧ t.todo = restF ∧ u.todo = restV := by
  have stateF := current.2.2.2.2.1.append.1
  have tokensF := Eof.root_tokens current.1
  have tokensV : d.frame.buffer "toks" = .ok (Simple.tokenBuffer a) :=
    (pair.buffers "toks" (by simp)).symm.trans tokensF.2
  obtain ⟨t,⟨checkedF⟩,⟨pathF⟩,liveF,frameF,callersF,tailF,afterF,keepF,effectF,immutable,memoryF,initializedF⟩ :=
    CallsEmitSource.call a c s name0 name1 name2 name3 site kind begin finish col available current.2.1 current.2.2.1
      tokensF bounds stateF (arguments (name0,u32 kind) (by simp)) (arguments (name1,u64 begin) (by simp))
      (arguments (name2,u64 finish) (by simp)) (arguments (name3,u64 col) (by simp)) todoF
  have targetTokens : S4Shape.V2.EmitProof.VTokens a d := ⟨by
    rw [S4Shape.V2.input_contract_eq]
    exact contract_of_public (RootSplit.Snapshot.root_source current.1) pair.memory,tokensV⟩
  have oldLookup := S4Shape.V2.EmitProof.token_lookup_v targetTokens
  have lookup : StoreLookupSound inlineProgram a d.frame (Simple.tokenLookup a) :=
    ⟨oldLookup.address,oldLookup.allowed,oldLookup.immutable⟩
  obtain ⟨u,⟨checkedV⟩,effectV,⟨pathV⟩,liveV,frameV,callersV,tailV,afterV,keepV,memoryV,initializedV⟩ :=
    RootInlineEmit.call_resources selected cert argumentSyntax owner a d s kind begin finish col available
      live lookup (S4Shape.V2.EmitProof.token_lengths_v targetTokens) (S4Shape.V2.EmitProof.token_nowrap_v targetTokens) bounds stateV eval0 eval1 eval2 eval3 todoV
  have plain : Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) :=
    clear_mutable (fn := LaserFragment.fn_935) rfl effectF
  have plainV : Effect inlineRoot d u (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) :=
    clear_mutable (fn := inlineRoot) rfl effectV
  have prefixTokens := EmitModelPrefix.token_prefix tokensF bounds current.2.2.2.2.2.1 pathF.bytes memoryF initializedF
  have after := current_after_emit current plain immutable afterF prefixTokens keepF
  have bytes : PublicEqual (Public a) t u := by
    intro addr member
    obtain ⟨memory,initialized⟩ := emit_models_agree a a c d s kind begin finish col rfl (show PublicEqual (Public a) c d from pair.memory) addr member
    exact ⟨(congrFun memoryF addr).trans (memory.trans (congrFun memoryV addr).symm),
      (congrFun initializedF addr).trans (initialized.trans (congrFun initializedV addr).symm)⟩
  have paired : Stages.StatePair a stage t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨bytes,?_,Projection.root_live u liveV,callersV.trans pair.callers,?_,?_⟩
    · intro name member
      change t.frame.buffer name = u.frame.buffer name
      rw [frameF,frameV]
      exact pair.buffers name member
    · intro name member
      have declared := RootProjection.stage_names stage name member
      have prior := Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals live.shape name declared
      have final := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals liveV.shape name declared
      by_cases ntok : name = "s@5117.ntok"
      · subst name
        exact (afterF ("s@5117.ntok",u64 (Structural.emitted s).ntok) (by simp [LexState.values,Structural.emitted])).trans
          (final.trans (afterV ("s@5117.ntok",u64 (Structural.emitted s).ntok) (by simp [LexState.values,Structural.emitted]))).symm
      · exact (keepF name ntok).trans ((pair.reads name member).trans
          (prior.trans ((keepV name declared ntok).symm.trans final.symm)))
    · change distinct (u.frame.buffers.map (·.name)) = true
      rw [frameV]; exact pair.bufferDistinct
  have larger : ∀ addr, TokenRange a s.ntok (if s.nref = 0 then 1 else 0) addr → rootWrites a addr := by
    intro addr wrote
    apply Or.inl
    have credit := bounds.2.2.2.1
    have room := credit.1
    have space := bounds.2.2.2.2.2.2.2.2.2
    have used : (if s.nref = 0 then 1 else 0) ≤ available := by
      by_cases zero : s.nref = 0
      · simpa [zero] using space zero
      · simp [zero]
    simp only [TokenRange,ByteRange] at wrote ⊢
    omega
  exact ⟨t,u,⟨checkedF.count,checkedF.steps,checkedF.safe,checkedF.immutable,plain.weaken larger⟩,
    ⟨checkedV.count,checkedV.steps,checkedV.safe,checkedV.immutable,plainV.weaken larger⟩,
    after,paired,plain,plainV.weaken larger,keepF,keepV,tailF,tailV⟩

#print axioms call
end SInline.RootEmitPair
