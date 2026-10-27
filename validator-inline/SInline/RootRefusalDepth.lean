import SInline.RootRefusalSelection

-- @ref LLP 0002.003#118-s4-the-route — restore bracket depth in both actual scalar programs before appending a refusal.
namespace SInline.RootRefusal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem depth_execF (a : EntryInput) (s : LexState) (count depth next refusal badCol : Nat)
    (seen : s.seen < 2^64) :
    Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals Scalar.readonly Hoare.CoreRules.Symbolic.noLengths
      (commonEnv a s count count depth next refusal badCol) Recovery.depthPart =
        .ok (depthEnv a s count depth next refusal badCol,none) := by
  rw [Recovery.depthPart_shape]
  by_cases positive : 0 < s.seen <;>
    simp [Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
      commonEnv,LexState.values,depthEnv,restoredDepth,Scalar.readonly,
      decl_lhs284,decl_rhs285,decl_ifResult283,decl_assignmentRhs286,decl_s_5117_depth,decl_index287,
      Hoare.unsigned_gt,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt seen,positive,
      List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Ty.accepts,u64,BEq.beq,instBEqWidth.beq,Value.asBool]

def depthV (a : EntryInput) (s : LexState) (count depth next refusal badCol : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.depth",u64 (restoredDepth s depth)),("$ifResult283",u64 (restoredDepth s depth))] ++
    commonEnv a s count count depth next refusal badCol

@[simp] private theorem declIfV : S4Shape.V2.shapeRoot.locals.find? (fun d => decide (d.name = "$ifResult283")) =
  some ⟨"$ifResult283",.int .w64 .unsigned .size,"$ifResult283"⟩ := rfl
@[simp] private theorem declDepthV : S4Shape.V2.shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.depth")) =
  some ⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩ := rfl

theorem depth_execV (a : EntryInput) (s : LexState) (count depth next refusal badCol : Nat)
    (seen : s.seen < 2^64) :
    Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals Scalar.readonly Hoare.CoreRules.Symbolic.noLengths
      (commonEnv a s count count depth next refusal badCol) Refusal.depthPart =
      .ok (depthV a s count depth next refusal badCol,none) := by
  rw [Refusal.depthPart_shape]
  by_cases positive : 0 < s.seen <;>
    simp [depthPartCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
      commonEnv,LexState.values,depthV,restoredDepth,Scalar.readonly,
      Hoare.unsigned_gt,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt seen,positive,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,u64,BEq.beq,instBEqWidth.beq,Value.asBool]

theorem depth_replay (a : EntryInput) (c d : Config) (s : LexState) (count depth next code badCol : Nat)
    (ready : Ready a c s count depth next code badCol) (stack : IndentStack a c a.scratch count s.base)
    (depthBound : depth ≤ s.base) (liveV : LiveFrame inlineRoot d) (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    ∃ t u, Checked lexerS3 a Recovery.depthPart c .normal [] t ∧
      Checked inlineProgram a Refusal.depthPart d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect inlineRoot d u (fun _ => False) ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ DepthReady a t s count depth next code badCol ∧
      Inputs t (("$index287",u64 s.nref)::commonEnv a (depthState s depth) count count depth next code badCol) := by
  have seenBound : s.seen < 2^64 := by
    have maximum : a.n ≤ 16777214 := ready.buffers.1.1.1
    have seen := ready.bounded.2.2.2.2.2.1
    omega
  obtain ⟨t,u,h,g,e,f,paired,k,j,agreeF,agreeV,localF,localV⟩ :=
    RootScalarLocal.block (stage := .recovery base) (target := .recovery base) a c d Recovery.depthPart Refusal.depthPart
      _ _ _ _ Scalar.readonly
      (by
        intro name member
        simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
          first | exact Or.inl ⟨_,rfl,rfl⟩ | exact Or.inr ⟨by simp [Scalar.readonly],by simp [Stages.readNames,Stages.coreNames,Stages.lineNames]⟩)
      Scalar.params ready.live pair liveV (agrees_of_inputs ready.reads) (agrees_of_inputs (common_variant pair ready.reads))
      (depth_execF a s count depth next code badCol seenBound) (depth_execV a s count depth next code badCol seenBound)
  have reads : Inputs t (commonEnv a (depthState s depth) count count depth next code badCol) := by
    apply inputs_of_agrees agreeF
    simp [depthEnv,commonEnv,LexState.values,depthState,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have current : Current a t (depthState s depth) count := by
    refine ⟨⟨context_of_same_bytes ready.buffers.1 e.1 localF.2.1 localF.2.2.1,e.1 ▸ ready.buffers.2⟩,
      Split.live_after ready.live e,e.2.1.trans ready.callers,depth_bounded ready.bounded depthBound,
      current_reads reads,tokenPrefix_of_same_bytes ready.tokens localF.2.1 localF.2.2.1,?_⟩
    simpa only [RefusalPrefix,Initialized,localF.2.1,localF.2.2.1,depthState] using ready.refs
  exact ⟨t,u,h,g,e,f,paired,⟨current,reads,Recovery.stack_local stack localF⟩,inputs_of_agrees agreeF (by
    simp [depthEnv,commonEnv,LexState.values,depthState,Hoare.CoreRules.Symbolic.read,Option.toExcept])⟩

#print axioms depth_replay
end SInline.RootRefusal
