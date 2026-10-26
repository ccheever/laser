import S4Shape.Callee.IdentLoop
import S4Shape.V2.Ident

-- @ref LLP 0002.003#118-s4-the-route — instantiate the existing range-loop execution and frozen first-stop equality at arbitrary q.
namespace S4Shape.Callee.IdentProof
open S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.V2.IdentProof S4Shape.IdentProof.Frozen
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem range_function_run (q : Program) (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944) (a : EntryInput) (d : Config) (start limit : Nat)
    (context : RangeContext a d) (ready : FrameReady V2.shapeIdent d)
    (inputs : Inputs d (rangeInitialEnv start limit)) (bound : start ≤ limit) (upper : limit ≤ a.n) :
    ∃ result final n,
      Segment q V2.shapeIdent.body d .returned [u64 result] final n ∧
      AccessSafe q a n {d with todo := .stmt V2.shapeIdent.body :: d.todo} ∧
      ImmutablePreserved q a d.state.mem final.state.mem ∧
      FirstStop (fun i => identAdmit a d.state.mem i limit) start limit result ∧
      Effect V2.shapeIdent d final (fun _ => False) := by
  let initBase := {d with todo := .stmt (.seq rangeLoop rangeAfter) :: d.todo}
  obtain ⟨middle,hinit,frameInit,effectInit,agreeInit,_⟩ := range_read_exec_sound q interface lookup initBase
    context.shape context.distinct context.source context.names (shapeFetch a d.state.mem)
    (range_fetch q interface a initBase context.source context.pools) (Simple.agrees_of_inputs inputs)
    context.live.bounds context.live.fresh context.live.rank context.live.ranks
    (range_init_exec a d.state.mem start limit)
  have contextMiddle : RangeContext a middle :=
    context.of_alloc frameInit (checked_callers (c := initBase) hinit) effectInit
  have facts : RangeFrame a start limit middle start := by
    refine ⟨contextMiddle,?_⟩
    intro pair member
    have read : Symbolic.read (rangeEnv start limit start) pair.1 = .ok pair.2 := by
      simp only [rangeEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl <;> rfl
    exact agreeInit _ _ read
  let loopBase := {middle with todo := .stmt rangeAfter :: d.todo}
  obtain ⟨last,result,hloop,frameLoop,effectLoop,lastFacts,stop⟩ :=
    range_loop_exact q interface lookup loopBase (facts.with_todo loopBase.todo) bound upper
  let final := {last with todo := .stmt (.ret [.local "i@857"]) :: .stmt .skip :: d.todo}
  have returned : Checked q a (.ret [.local "i@857"])
      {last with todo := .stmt .skip :: d.todo} .returned [u64 result] final := by
    apply checked_return
    simp only [Validator.Showcase.FragmentV1.evalList,Validator.Showcase.FragmentV1.eval,
      range_cursor lastFacts,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have after_ : Checked q a rangeAfter {last with todo := d.todo} .returned [u64 result] final :=
    checked_seq_exit returned (by decide)
  have body : Checked q a V2.shapeIdent.body d .returned [u64 result] final := by
    rw [ident_body]
    change Checked q a (.seq rangeInit (.seq rangeLoop rangeAfter)) d .returned [u64 result] final
    exact checked_seq hinit (checked_seq hloop after_)
  have finalFrame : final.frame = d.frame := frameLoop.trans frameInit
  have finalEffect : AllocReadEffect rangeProtected d.frame d.state final.state :=
    effectInit.trans (by simpa only [loopBase,initBase,frameInit] using effectLoop)
  have paramsEq : V2.shapeIdent.params.flatMap paramNames = rangeProtected := by rw [ident_params]; rfl
  have effect : Effect V2.shapeIdent d final (fun _ => False) :=
    effect_of_alloc_read ready finalFrame (segment_callers body.segment)
      (by simpa only [paramsEq] using finalEffect)
  exact ⟨result,final,body.count,body.segment,body.safe,body.immutable,
    by simpa only [loopBase,effectInit.memory] using stop,effect⟩


def VariantIdentExact (q : Program) : Prop :=
  ∀ af av c d start limit, FrozenIdentEntry af c c start limit →
    EntryPair LaserFragment.fn_945 V2.shapeIdent (Public af) c d →
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract q av d.state.mem → Callee.PoolsReady q av d →
    ∃ result t n,
      Segment q V2.shapeIdent.body d .returned [u64 result] t n ∧
      AccessSafe q av n {d with todo := .stmt V2.shapeIdent.body :: d.todo} ∧
      ImmutablePreserved q av d.state.mem t.state.mem ∧
      FirstStop (fun i => identAdmit af c.state.mem i limit) start limit result ∧
      Effect V2.shapeIdent d t (fun _ => False)

theorem variant_ident_exact (q : Program) (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944) : VariantIdentExact q := by
  intro af av c d start limit pre entries same contract pools
  rcases pre with ⟨entry,source,lower,upper,inputs⟩
  have contractV2 : InputContract V2.shapeProgram av d.state.mem := by
    rw [V2.input_contract_eq,← interface.contract]
    exact contract
  have poolsV2 : V2.PoolsReady av d := by
    simpa only [Callee.PoolsReady,V2.PoolsReady,V2.constants_eq,interface.constants] using pools
  have context := V2.IdentProof.entry_context source entries same contractV2 poolsV2
  have inputsV : Inputs d (rangeInitialEnv start limit) := by
    intro pair member
    simp only [rangeInitialEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact (entries.formals "start@811" (by simp [LaserFragment.fn_945,paramNames])).symm.trans
        (inputs ("start@811",u64 start) (by simp))
    · exact (entries.formals "limit@824" (by simp [LaserFragment.fn_945,paramNames])).symm.trans
        (inputs ("limit@824",u64 limit) (by simp))
  have upperV : limit ≤ av.n := by simpa only [same.2.2.2.2.1] using upper
  obtain ⟨result,final,n,path,safe,immutable,stop,effect⟩ :=
    range_function_run q interface lookup av d start limit context entries.variantReady inputsV lower upperV
  refine ⟨result,final,n,path,safe,immutable,?_,effect⟩
  rw [admit_of_entry source entries same limit upper]
  exact stop


theorem ident_refines (q : Program) (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944) : Callee.IdentRefines q V2.shapeIdent := by
  intro af av c d pre entries same contract pools
  rcases pre with ⟨start,limit,entry,source,hstart,hlimit,inputs⟩
  have pre' : FrozenIdentEntry af c c start limit := ⟨entry,source,hstart,hlimit,inputs⟩
  have summary := frozen_ident_exact af c start limit LaserFragment.fn_945 (by rfl)
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ := summary c ⟨entries.frozenReady.1,pre'⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    obtain ⟨⟨j,values,stop⟩,effectF⟩ := post
    subst vs
    obtain ⟨jv,u,nv,variant,safeV,immutableV,stopV,effectV⟩ :=
      variant_ident_exact q interface lookup af av c d start limit pre' entries same contract pools
    have equal := first_stop_unique (fun i => identAdmit af c.state.mem i limit) stop stopV
    subst jv
    have formals : ∀ name ∈ LaserFragment.fn_945.params.flatMap paramNames,
        t.frame.read t.state name = u.frame.read u.state name := by
      intro name member
      obtain ⟨_,_,_,_,_,_,_,formalF,_⟩ := effectF
      obtain ⟨_,_,_,_,_,_,_,formalV,_⟩ := effectV
      have memberV : name ∈ V2.shapeIdent.params.flatMap paramNames := by rw [entries.parameterModes]; exact member
      exact (formalF name member (by simp)).trans
        ((entries.formals name member).trans (formalV name memberV (by simp)).symm)
    have cells := caller_cells_equal entries effectF effectV formals
    have bytes : PublicEqual (Public af) t u := by
      intro addr member
      obtain ⟨_,_,_,_,frameF,_,_,_,_⟩ := effectF
      obtain ⟨_,_,_,_,frameV,_,_,_,_⟩ := effectV
      obtain ⟨memF,initF⟩ := frameF addr (by simp)
      obtain ⟨memV,initV⟩ := frameV addr (by simp)
      obtain ⟨mem,init⟩ := entries.memory addr member
      exact ⟨memF.trans (mem.trans memV.symm),initF.trans (init.trans initV.symm)⟩
    exact ⟨[u64 j],t,u,n,nv,segment,variant,safe,safeV,immutable,immutableV,bytes,formals,cells,effectF,effectV⟩


#print axioms range_function_run
#print axioms variant_ident_exact
#print axioms ident_refines
end S4Shape.Callee.IdentProof
