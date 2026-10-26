import S4Shape.V2.RootJoint.ChoicePair

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's checked depth reset and pair the literal assignment with exact state reads.
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem depth_decl : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.depth")) =
  some ⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩ := rfl

theorem depth_pair (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (pair : Stages.StatePair a (.lineTail base) c d) (rhs : Inputs c [("$assignmentRhs124",u64 0)]) :
    ∃ t u, Checked lexerS3 a Snapshot.depthAssign c .normal [] t ∧ Checked shapeProgram a depthAssign d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Effect shapeRoot d u (fun _ => False) ∧
      Current a t (zeroDepth s) count ∧ IndentStack a t a.scratch count paid ∧
      Stages.StatePair a (.lineTail base) t u ∧ Keeps depthKeep c t ∧ Keeps depthKeep d u := by
  obtain ⟨t,checkedF,effectF,currentF,stackF,keptF⟩ := depth_assign_checked a c s count paid current stack rhs
  have code : depthAssign = .assign "s@5117.depth" (.lit (u64 0)) := rfl
  have executed : CoreRules.Symbolic.exec shapeRoot.locals depthKeep CoreRules.Symbolic.noLengths [] depthAssign =
      .ok ([("s@5117.depth",u64 0)],none) := by
    rw [code]
    apply CoreRules.Symbolic.pure_assign (value := u64 0) _ depth_decl (by decide +kernel) rfl
    rfl
  obtain ⟨u,checkedV,frameV,localV,agreeV⟩ := CoreRules.Symbolic.exec_sound shapeProgram a depthAssign d pair.live.shape
    pair.live.distinct (by intro name value read; contradiction) (CoreRules.Symbolic.noLengths_sound _ _) executed
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have paramsV : ∀ name ∈ shapeRoot.params.flatMap paramNames, name ∈ depthKeep := by
    have params : shapeRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
    rw [params]; simp [depthKeep,keep]
  have effectV := effect_of_local pair.live frameV callersV (effect_params_of_subset localV paramsV)
  have keptV : Keeps depthKeep d u := fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member
  have bytes := public_equal_of_effects pair.memory effectF effectV (fun _ h => h.elim)
  have after : Stages.StatePair a (.lineTail base) t u := by
    refine ⟨bytes,?_,Split.live_after pair.live effectV,callersV.trans pair.callers,?_,?_⟩
    · intro name member; rw [effectF.1,frameV]; exact pair.buffers name member
    · intro name member
      by_cases same : name = "s@5117.depth"
      · subst name
        exact (currentF.2.2.2.2.1 ("s@5117.depth",u64 0) (by simp [LexState.values,zeroDepth])).trans
          (agreeV _ _ (by simp [CoreRules.Symbolic.read,Option.toExcept])).symm
      · have kept : name ∈ depthKeep := List.mem_filter.mpr ⟨StageBlocks.line_names name member,by simpa using same⟩
        exact (keptF name kept).trans ((pair.reads name member).trans (keptV name kept).symm)
    · rw [frameV]; exact pair.bufferDistinct
  exact ⟨t,u,checkedF,checkedV,effectF,effectV,currentF,stackF,after,keptF,keptV⟩

private theorem source_setup : CoreRules.Symbolic.exec LaserFragment.fn_935.locals keep CoreRules.Symbolic.noLengths [] Snapshot.depthSetup =
    .ok ([("$assignmentRhs124",u64 0)],none) := by
  have code : Snapshot.depthSetup = .assign "$assignmentRhs124" (.lit (u64 0)) := rfl
  rw [code]
  apply CoreRules.Symbolic.pure_assign (value := u64 0) _ (by rfl) (by decide +kernel) rfl
  rfl
private theorem variant_setup : CoreRules.Symbolic.exec shapeRoot.locals keep CoreRules.Symbolic.noLengths [] depthSetup = .ok ([],none) := by
  have code : depthSetup = .skip := rfl
  rw [code]; rfl

theorem yes_pair (calls : EmitCalls) (emit : EmitRefines) (a : EntryInput) (c d : Config) (s : LexState) (count : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count s.base)
    (ledger : Ledger a s count) (positive : 0 < s.depth) (pair : Stages.StatePair a (.lineTail base) c d) :
    ∃ t u, Checked lexerS3 a declYes c .normal [] t ∧ Checked shapeProgram a yes d .normal [] u ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect shapeRoot d u (rootWrites a) ∧
      Current a t (resetState s) count ∧ IndentStack a t a.scratch count s.base ∧
      Stages.StatePair a (.lineTail base) t u ∧ Keeps postKeep c t ∧ Keeps postKeep d u := by
  have pending : pendingNewline s = 1 := by simp [pendingNewline,show s.depth ≠ 0 by omega]
  have credit : Credit a s.ntok 1 := by
    have old := ledger.1.2.2.2
    rw [pending] at old
    exact ⟨by have := old.1; omega,old.2⟩
  obtain ⟨p,q,h1,g1,e1,f1,pair1,k1,l1,a1,b1⟩ := StageBlocks.pure a
    {c with todo := .stmt (.seq Snapshot.depthAssign Snapshot.newlineChoice) :: c.todo}
    {d with todo := .stmt (.seq depthAssign newlineChoice) :: d.todo}
    Snapshot.depthSetup depthSetup [] [] _ [] (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _)
    (by intro nv member; contradiction) (by intro nv member; contradiction) source_setup variant_setup
  have rhs := inputs_of_agrees a1 (xs := [("$assignmentRhs124",u64 0)]) (by simp [CoreRules.Symbolic.read,Option.toExcept])
  have cm1 := current_after_scalar current e1 h1.immutable (Keeps.state k1)
  have sm1 := stack_after_pure e1 stack
  obtain ⟨r,v,h2,g2,e2,f2,cm2,sm2,pair2,k2,l2⟩ := depth_pair a
    {p with todo := .stmt Snapshot.newlineChoice :: c.todo} {q with todo := .stmt newlineChoice :: d.todo} s count s.base
    (current_todo cm1 _) sm1 (AttributeStep.pair_todo pair1 _ _) rhs
  obtain ⟨t,u,h3,g3,e3,f3,ct,st,paired,k3,l3⟩ := choice_pair calls emit a {r with todo := c.todo} {v with todo := d.todo}
    (zeroDepth s) count s.base (current_todo cm2 _) sm2 credit (AttributeStep.pair_todo pair2 _ _)
  refine ⟨t,u,?_,?_,(e1.weaken (fun _ h => h.elim)).trans ((e2.weaken (fun _ h => h.elim)).trans e3),
    (f1.weaken (fun _ h => h.elim)).trans ((f2.weaken (fun _ h => h.elim)).trans f3),?_,st,paired,?_,?_⟩
  · rw [declYes_shape]; exact checked_seq h1 (checked_seq h2 h3)
  · rw [yes_shape]; exact checked_seq g1 (checked_seq g2 g3)
  · simpa only [resetState,emitted,zeroDepth] using ct
  all_goals
    intro name member
    have parts := List.mem_filter.mp member
    have ne := Bool.and_eq_true_iff.mp parts.2
    have in2 : name ∈ depthKeep := List.mem_filter.mpr ⟨parts.1,ne.2⟩
    have in3 : name ∈ manualKeep := List.mem_filter.mpr ⟨parts.1,ne.1⟩
    first | exact (k3 name in3).trans ((k2 name in2).trans (k1 name parts.1))
          | exact (l3 name in3).trans ((l2 name in2).trans (l1 name parts.1))

#print axioms depth_pair
#print axioms yes_pair
end S4Shape.V2.RootJoint.SnapshotCopy.Declaration
