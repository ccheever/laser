import S4Shape.V2.Prep.ScanLoopCoverage
import S4Shape.V2.Prep.ScanFragmentCoverage

-- @ref LLP 0002.003#118-s4-the-route — construct one covered frozen scan run from its original entry and use its actual return to bound every original-activation call.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {accept : Config → Prop}

 theorem scan_covered_run (a : EntryInput) (before : Config)
    (initial : LexState) (start finish available : Nat)
    (entryReady : Entry LaserFragment.fn_934 before before)
    (ready : ScanReady a before initial start finish available)
    (inputs : Inputs before (initial.values "s@1319" ++
      [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (ordinary : ∀ point, ¬ Relevant point → accept point)
    (comments : CommentCovered accept a initial start finish available)
    (ident : RoutingCovered accept a IdentifierPunctuation initial start finish available)
    (decimal : RoutingCovered accept a (fun byte => digitByte byte = true) initial start finish available)
    (quoted : RoutingCovered accept a QuotedColor initial start finish available) :
    ∃ t n, Steps lexerS3 n {before with todo := .stmt LaserFragment.fn_934.body :: before.todo} t ∧
      Covers accept n {before with todo := .stmt LaserFragment.fn_934.body :: before.todo} ∧
      t.frame = before.frame ∧ t.callers = before.callers ∧
      ∃ es rest, t.todo = .stmt (.ret es) :: rest := by
  let ret : Stmt := .ret [.lit (u32 0)]
  let rest : Stmt := .seq outer ret
  let entry := {before with todo := .stmt rest :: before.todo}
  obtain ⟨t,init,frame,localEffect,tInv⟩ := initialization_checked a entry initial start finish available
    entryReady.2 ready inputs
  have callers : t.callers = before.callers := by cases init.segment <;> assumption
  have initEffect : Effect LaserFragment.fn_934 before t (scanWrites a initial start finish) scanMutable :=
    ((effect_of_local entryReady.2.live frame callers localEffect).weaken
      (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have tLive := Split.live_after entryReady.2.live initEffect
  have tEnd : Inputs t [("end@1289",u64 finish)] := by
    intro nv member
    have eq : nv = ("end@1289",u64 finish) := List.mem_singleton.mp member
    subst nv
    exact (initEffect.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames])
      (by simp [scanMutable])).trans (inputs ("end@1289",u64 finish) (by simp))
  let head := {t with todo := headTasks none (.stmt ret :: before.todo)}
  have enter : step lexerS3 {t with todo := .stmt rest :: before.todo} =
      .next {t with todo := .stmt outer :: .stmt ret :: before.todo} := rfl
  have source := ready.1
  have seed : Seed a before initial start finish := by
    rcases ready with ⟨_,_,_,_,_,baseBound,nonempty,_,depth,_,_,_,_,nonspace,noncomment,_⟩
    exact ⟨⟨depth,baseBound⟩,nonempty,nonspace,noncomment⟩
  have headSeed : Seed a head initial start finish :=
    seed_preserved seed source tInv.2.2.2.2.2.2.1 init.immutable
  let h : Head := ⟨head,initial,start,none⟩
  have headInv : Inv a before initial start finish available before.todo h :=
    ⟨Split.live_todo tLive _,tInv,scan_header_flags_initial ready,tEnd,rfl,Or.inl rfl,initEffect,headSeed⟩
  obtain ⟨u,path,vs,es,remaining,returned,pending,values⟩ :=
    loop_covered a ordinary before initial start finish available comments ident decimal quoted before.todo h headInv
  have setup : Steps lexerS3 (1+(init.count+(1+1)))
      {before with todo := .stmt LaserFragment.fn_934.body :: before.todo} head := by
    have initTodo : t.todo = .stmt rest :: before.todo := by cases init.segment <;> assumption
    have enter' : step lexerS3 t = .next {t with todo := .stmt outer :: .stmt ret :: before.todo} := by
      rwa [Split.restore_todo initTodo] at enter
    have seqStep := step_seq lexerS3 before initialization rest
    have loopStep : step lexerS3 {t with todo := .stmt outer :: .stmt ret :: before.todo} = .next head := rfl
    have chain := (Steps.single seqStep).trans (init.segment.path.trans
      ((Steps.single enter').trans (Steps.single loopStep)))
    simpa only [body_shape,Nat.add_assoc,rest,outer,ret,zero32] using chain
  have setupCovered := Covers.noAllocation ordinary setup localEffect.1
  refine ⟨u,_,setup.trans path.steps,?_,path.effect.1.trans frame,path.effect.2.1.trans callers,es,remaining,pending⟩
  exact setupCovered.trans setup frame callers path.covers

 theorem call_before_return
    (live : LiveFrame LaserFragment.fn_934 entry)
    (run : Steps lexerS3 n {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} t)
    (frame : t.frame = entry.frame) (callers : t.callers = entry.callers)
    (returned : ∃ es rest, t.todo = .stmt (.ret es) :: rest)
    (prefix_ : Steps lexerS3 k {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame) (call : CallHead c) : k < n := by
  apply Nat.lt_of_not_ge
  intro bound
  have suffix_ := cancel_prefix run prefix_ bound
  obtain ⟨es,rest,pending⟩ := returned
  have old := live_old live
  have counter : entry.state.nextCell ≤ t.state.nextCell := steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo}) run
  have exclude : ∀ saved ∈ t.callers, saved.frame ≠ entry.frame := by
    rw [callers]
    exact live_exclude live
  generalize remainingEq : k-n = remaining at suffix_
  cases suffix_ with
  | refl =>
    obtain ⟨dst,name,args,site,tail,head⟩ := call
    cases (List.cons.inj (head.symm.trans pending)).1
  | cons first later =>
    have absent := frameAbsent_steps old (Nat.le_trans counter (step_nextCell_mono first))
      (return_next_frameAbsent pending frame exclude first) later
    exact absent.1 same

#print axioms scan_covered_run
#print axioms call_before_return
end S4Shape.Callee.ScanCoverage
