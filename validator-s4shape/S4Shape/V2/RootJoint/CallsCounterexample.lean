import S4Shape.V2.RootJoint.CallsObstruction
import S4Shape.V2.RootJoint.CallsProjection

-- @ref LLP 0002.003#118-s4-the-route — exercise the existing local trim interface on an admitted source state and an eighty-cell paired target.
namespace S4Shape.V2.RootJoint.Legacy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private def probe : Stmt :=
  .seq (.assign "$callArgument67" (.lit (u64 0)))
    (.seq (.assign "$callArgument68" (.lit (u64 0)))
      (.seq (.assign "next@5638" (.lit (u64 0)))
        (.assign "physical_end@5453" (.lit (u64 0)))))

private def probeValues : CoreRules.Symbolic.Env :=
  [("physical_end@5453",u64 0),("next@5638",u64 0),("$callArgument68",u64 0),("$callArgument67",u64 0)]

private theorem probe_exec (env : CoreRules.Symbolic.Env) (lengths : Name → EvalM Value) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals RootPhysical.rootParams lengths env probe =
      .ok (probeValues ++ env,none) := rfl

/-- This is a failure of the proposed local admission interface, without any
assumption about successful V2 execution. The source invariant is obtained from
S3's proved initialization under its original input contract. -/
theorem no_trimCalls_of_input (input : InputContract lexerS3 a memory) : ¬ Physical.TrimCalls := by
  intro calls
  have pre : RootPre a (RootSplit.Init.config a memory) :=
    ⟨rfl,memory,input,Validator.S3.entry_start a memory⟩
  obtain ⟨h,path,inv,state,count,previous,mem,init,reads,constants⟩ :=
    RootMemory.SourceInitialization.header_with_model a _ pre
  have current := RootPhysical.header_current inv
  rw [state,count] at current
  have ready : RootPhysical.Ready a RootSplit.Init.zero 1 [] h.c :=
    ⟨current,by
      intro nv member
      have eq := List.mem_singleton.mp member
      subst nv
      exact constants _ (by simp)⟩
  obtain ⟨c,checked,ready⟩ := RootPhysical.scalar_checked a h.c RootSplit.Init.zero RootSplit.Init.zero 1 []
    probeValues probe (probeValues ++ RootPhysical.env a RootSplit.Init.zero 1) ready current.2.2.2.1
    rfl rfl (probe_exec _ _) (by
      intro nv member
      simp only [probeValues,RootPhysical.env,LexState.values,List.mem_append,List.mem_cons,
        List.not_mem_nil,or_false,or_assoc] at member
      rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> rfl)
  have consumed := ready.2 ("consumed@5293",u64 a.n) (by simp)
  have pair : Stages.StatePair a (.header none) c (CallsProjection.project a c) :=
    CallsProjection.pair ready.1 consumed
  have trimReady : RootPhysical.Ready a RootSplit.Init.zero 1
      [("next@5638",u64 0),("$callArgument67",u64 0),("$callArgument68",u64 0)] c := by
    refine ⟨ready.1,?_⟩
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl <;> exact ready.2 _ (by simp [probeValues])
  have sourceInputs : Inputs c
      ([("next@5638",u64 0),("physical_end@5453",u64 0)] ++ RootPhysical.env a RootSplit.Init.zero 1) := by
    intro nv member
    apply RootPhysical.ready_env ready nv
    simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member ⊢
    rcases member with (rfl|rfl)|member
    · exact Or.inl (by simp [probeValues])
    · exact Or.inl (by simp [probeValues])
    · exact Or.inr member
  have declarations : ∀ nv ∈
      ([("next@5638",u64 0),("physical_end@5453",u64 0)] ++ RootPhysical.env a RootSplit.Init.zero 1),
      ∃ decl ∈ shapeRoot.locals, decl.name = nv.1 := by
    have checked : ([("next@5638",u64 0),("physical_end@5453",u64 0)] ++
        RootPhysical.env a RootSplit.Init.zero 1).all
        (fun nv => shapeRoot.locals.any (·.name == nv.1)) = true := by
      change (["next@5638","physical_end@5453","s@5117.ntok","s@5117.nref","s@5117.depth",
        "s@5117.line","s@5117.base","s@5117.seen","s@5117.first","s@5117.second",
        "count@5214","n@4773","tok_cap@4807","consumed@5293"] : List Name).all
        (fun name => shapeRoot.locals.any (·.name == name)) = true
      decide +kernel
    intro nv member
    obtain ⟨decl,inList,named⟩ := List.any_eq_true.mp (List.all_eq_true.mp checked nv member)
    exact ⟨decl,inList,by simpa using named⟩
  have inputs := CallsProjection.inputs (a := a) sourceInputs declarations
  let cf := {c with todo := [.stmt RootPhysical.trimCall]}
  let dv := {CallsProjection.project a c with todo := [.stmt Physical.trimCall]}
  obtain ⟨setup,_,_,_⟩ := calls a RootSplit.Init.zero 1 0 0 none cf dv (by decide) (Nat.zero_le _)
    (RootPhysical.ready_stable _ _ trimReady) (AttributeStep.pair_todo pair _ _) inputs [] [] rfl rfl
  have bound := trimmed_caller_bound setup (Split.live_todo ready.1.2.1 _)
  change 249 ≤ 80 at bound
  omega

theorem no_subrows_of_input (input : InputContract lexerS3 a memory) : ¬ Subrows :=
  fun rows => no_trimCalls_of_input input rows.trimCalls

#print axioms no_trimCalls_of_input
#print axioms no_subrows_of_input
end S4Shape.V2.RootJoint.Legacy
