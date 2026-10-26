import S4Shape.V2.RootJoint.CallsEmitRun
import S4Shape.V2.RootJoint.CallsEmitSource
import S4Shape.V2.RootJoint.DeclarationEmission
import S4Shape.V2.RootJoint.DedentCalls

-- @ref LLP 0002.003#118-s4-the-route — pair source and literal emit directly at any root stage while retaining checked prefixes and full caller effects.
namespace S4Shape.V2.RootJoint.CallsEmitPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.Structural S4Shape.EmitProof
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

theorem call (a : EntryInput) (c d : Config) (s : LexState) (count : Nat)
    (current : Current a c s count) (pair : Stages.StatePair a stage c d)
    (name0 name1 name2 name3 : Name) (arg0 arg1 arg2 arg3 : Expr) (site : Site)
    (kind begin finish col available : Nat) (bounds : EmitBounds a s kind begin finish col available)
    (stateV : Inputs d (s.values "s@5117"))
    (arguments : Inputs c [(name0,u32 kind),(name1,u64 begin),(name2,u64 finish),(name3,u64 col)])
    (eval0 : eval d.frame d.state arg0 = .ok (u32 kind))
    (eval1 : eval d.frame d.state arg1 = .ok (u64 begin))
    (eval2 : eval d.frame d.state arg2 = .ok (u64 finish))
    (eval3 : eval d.frame d.state arg3 = .ok (u64 col))
    (safe0 : ∃ roots, Showcase.FragmentV1.reads d.frame arg0 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (safe1 : ∃ roots, Showcase.FragmentV1.reads d.frame arg1 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (safe2 : ∃ roots, Showcase.FragmentV1.reads d.frame arg2 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (safe3 : ∃ roots, Showcase.FragmentV1.reads d.frame arg3 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (todoF : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local name0),.value (.local name1),
      .value (.local name2),.value (.local name3),.inout (LexState.names "s@5117")] site) :: restF)
    (todoV : d.todo = .stmt (.call [] "emit" [.buffer "toks",.value arg0,.value arg1,
      .value arg2,.value arg3,.inout (LexState.names "s@5117")] site) :: restV) :
    ∃ t u, RootSplit.Path a c t ∧
      VariantPath a shapeRoot (rootWrites a) [] d u ∧ Current a t (Structural.emitted s) count ∧
      Stages.StatePair a stage t u ∧
      Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ∧
      Effect shapeRoot d u (rootWrites a) ∧
      (∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name) ∧
      (∀ name, name ≠ "s@5117.ntok" → u.frame.read u.state name = d.frame.read d.state name) ∧ t.todo = restF ∧ u.todo = restV := by
  have stateF := current.2.2.2.2.1.append.1
  have tokensF := Eof.root_tokens current.1
  have tokensV : d.frame.buffer "toks" = .ok (Simple.tokenBuffer a) :=
    (pair.buffers "toks" (by simp)).symm.trans tokensF.2
  obtain ⟨t,⟨checkedF⟩,⟨pathF⟩,liveF,frameF,callersF,tailF,afterF,keepF,effectF,immutable,memoryF,initializedF⟩ :=
    CallsEmitSource.call a c s name0 name1 name2 name3 site kind begin finish col available current.2.1 current.2.2.1
      tokensF bounds stateF (arguments (name0,u32 kind) (by simp)) (arguments (name1,u64 begin) (by simp))
      (arguments (name2,u64 finish) (by simp)) (arguments (name3,u64 col) (by simp)) todoF
  obtain ⟨u,⟨checkedV⟩,effectV,⟨pathV⟩,liveV,frameV,callersV,tailV,afterV,keepV,memoryV,initializedV⟩ :=
    CallsEmitRun.call a d s arg0 arg1 arg2 arg3 site kind begin finish col available pair.live pair.callers
      tokensV pair.bufferDistinct current.1.1.1 bounds stateV eval0 eval1 eval2 eval3 safe0 safe1 safe2 safe3 todoV
  have plain : Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) :=
    clear_mutable (fn := LaserFragment.fn_935) rfl effectF
  have plainV : Effect shapeRoot d u (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) :=
    clear_mutable (fn := shapeRoot) rfl effectV
  have prefixTokens := EmitModelPrefix.token_prefix tokensF bounds current.2.2.2.2.2.1 pathF.bytes memoryF initializedF
  have after := current_after_emit current plain immutable afterF prefixTokens keepF
  have bytes : PublicEqual (Public a) t u := by
    intro addr member
    obtain ⟨memory,initialized⟩ := emit_models_agree a a c d s kind begin finish col rfl pair.memory addr member
    exact ⟨(congrFun memoryF addr).trans (memory.trans (congrFun memoryV addr).symm),
      (congrFun initializedF addr).trans (initialized.trans (congrFun initializedV addr).symm)⟩
  have paired : Stages.StatePair a stage t u := by
    refine ⟨bytes,?_,liveV,callersV.trans pair.callers,?_,by rw [frameV]; exact pair.bufferDistinct⟩
    · intro name member
      rw [frameF,frameV]
      exact pair.buffers name member
    · intro name member
      by_cases ntok : name = "s@5117.ntok"
      · subst name
        exact (afterF ("s@5117.ntok",u64 (Structural.emitted s).ntok) (by simp [LexState.values,Structural.emitted])).trans
          (afterV ("s@5117.ntok",u64 (Structural.emitted s).ntok) (by simp [LexState.values,Structural.emitted])).symm
      · exact (keepF name ntok).trans ((pair.reads name member).trans (keepV name ntok).symm)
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
end S4Shape.V2.RootJoint.CallsEmitPair
