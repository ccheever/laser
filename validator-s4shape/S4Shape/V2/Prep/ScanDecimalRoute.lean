import S4Shape.V2.Prep.ScanDecimalCoverage
import S4Shape.V2.Prep.ScanCommitCoverage

-- @ref LLP 0002.003#118-s4-the-route — compose the number helper admission and its actual return with the already-covered numeric loops.
namespace S4Shape.Callee.ScanCoverage.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic ScanDecimal ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary
attribute [local simp] stableKeep Scan.scanKeep

 theorem overflow_path (a : EntryInput) (helpers : HelperSummaries a)
    (admit : SizeAdmission accept a .number) (c : Config)
    (initial current : LexState) (start finish begin cursor available : Nat) (flag : Bool) (tail : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (known : Inputs c (tokenEnv begin cursor finish initial.base))
    (flagRead : Inputs c [("exponent@2293",.bool flag)])
    (number : flag = true → NumberSlice a c.state.mem begin cursor)
    (pending : c.todo = .stmt overflow :: tail) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (tokenEnv begin cursor finish initial.base) ∧
      (t.todo = tail ∨ t.todo = .stmt (.ret [.lit (u32 3)]) :: tail) := by
  cases flag with
  | false =>
    have run : stableExec a c.state.mem [("exponent@2293",.bool false)] overflow =
        .ok ([("$shortCircuitResult203",.bool false),("$shortCircuitLeft202",.bool false),
          ("exponent@2293",.bool false)],.normal) := by
      change execControl _ _ _ _ _ _ = _; number_cert
    obtain ⟨t,path,after,tInv,tTodo,tFrame,tEffect,tAgree⟩ := stable_stage (ordinary := ordinary) a c initial current
      start finish cursor available live inv pending flagRead run
    exact ⟨t,path,after,tInv,preserved_inputs tFrame tEffect known token_stable_names,Or.inl tTodo⟩
  | true =>
    obtain ⟨h,headPath,hLive,hInv,hKnown,hMem,hArgs,hTodo⟩ :=
      overflow_to_call (ordinary := ordinary) a c initial current start finish begin cursor available tail live inv known flagRead pending
    let branches : List Task := .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip :: tail
    let callBase := {h with todo := []}
    have numberAtCall : NumberSlice a callBase.state.mem begin cursor := by
      change NumberSlice a h.state.mem begin cursor
      rw [hMem]
      exact number rfl
    obtain ⟨raw,result,checked,rawLive,uInv,uEffect,resultRead,reads⟩ := Scan.number_preserves_scan a helpers
      callBase initial current start finish cursor available begin cursor (Split.live_todo hLive _) hInv hArgs numberAtCall
    let u := {raw with todo := .stmt overflowCopy :: branches}
    have uLive : LiveFrame LaserFragment.fn_934 u := Split.live_todo rawLive _
    have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
    have callPath : Path accept a initial start finish h u := by
      let actualBase := {h with todo := .stmt overflowCopy :: branches}
      have effect : Effect LaserFragment.fn_934 actualBase raw (scanWrites a initial start finish) scanMutable :=
        (uEffect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
      have admitted : accept h := admit h ⟨Scan.numberSite.firstArgument,Scan.numberSite.lastArgument,
        Scan.numberSite.destination,Scan.numberSite.site,_,begin,cursor,hTodo,
        hArgs (Scan.numberSite.firstArgument,u64 begin) (by simp),hArgs (Scan.numberSite.lastArgument,u64 cursor) (by simp),numberAtCall⟩
      have path := checked_call_path (c := actualBase) (Split.live_todo hLive _) ordinary checked effect
        (by
          change accept {h with todo := .stmt Scan.numberStatement :: .stmt overflowCopy :: branches}
          rw [Split.restore_todo hTodo]
          exact admitted)
      change Path accept a initial start finish
        {h with todo := .stmt Scan.numberStatement :: .stmt overflowCopy :: branches}
        {raw with todo := raw.todo ++ .stmt overflowCopy :: branches} at path
      rw [Split.restore_todo hTodo,rawTodo,List.nil_append] at path
      exact path
    have uTodo : u.todo = .stmt overflowCopy :: branches := rfl
    have uKnown : Inputs u (tokenEnv begin cursor finish initial.base) := by
      intro nv member
      have different : nv.1 ≠ Scan.numberSite.destination := by
        simp only [tokenEnv,numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl | rfl | rfl) | rfl <;> simp [Scan.numberSite]
      rw [reads nv.1 different]
      exact hKnown nv member
    have copyInput : Inputs u [("$callResult206",.bool result)] := by
      intro nv member; have eq := List.mem_singleton.mp member; subst nv
      exact resultRead
    have copyRun : stableExec a u.state.mem [("$callResult206",.bool result)] overflowCopy =
        .ok ([("$shortCircuitResult203",.bool result),("$callResult206",.bool result)],.normal) := by
      change execControl _ _ _ _ _ _ = _; number_cert
    obtain ⟨v,copyPath,vLive,vInv,vTodo,vFrame,vEffect,vAgree⟩ := stable_stage (ordinary := ordinary) a u initial current
      start finish cursor available uLive uInv uTodo copyInput copyRun
    have vKnown := preserved_inputs vFrame vEffect uKnown token_stable_names
    have vRead : v.frame.read v.state "$shortCircuitResult203" = .ok (.bool result) :=
      vAgree _ _ (by simp [Symbolic.read,Option.toExcept])
    let selected := {v with todo := .stmt (if result then .ret [.lit (u32 3)] else .skip) :: tail}
    have selectPath : Path accept a initial start finish v selected := Path.todoStep ordinary a vLive (by
      simp [step,perform,vTodo,branches,evalBool,Showcase.FragmentV1.eval,Value.asBool,vRead,
        Bind.bind,Except.bind,Pure.pure,Except.pure,selected])
    have prefixPath := headPath.trans (callPath.trans (copyPath.trans selectPath))
    cases result with
    | true =>
      exact ⟨selected,prefixPath,Split.live_todo vLive _,vInv,vKnown,Or.inr rfl⟩
    | false =>
      let target := {v with todo := tail}
      have skipPath : Path accept a initial start finish selected target :=
        Path.todoStep ordinary a (Split.live_todo vLive _) rfl
      exact ⟨target,prefixPath.trans skipPath,Split.live_todo vLive _,vInv,vKnown,Or.inl rfl⟩

theorem covered (a : EntryInput) (helpers : HelperSummaries a)
    (initial : LexState) (start finish available : Nat) (admit : SizeAdmission accept a .number)
    (commit : Commit.CommitCovered accept a initial start finish available) :
    RoutingCovered accept a (fun byte => digitByte byte = true) initial start finish available := by
  intro c current cursor rest ready digit
  obtain ⟨d,entryPath,dLive,dInv,dTodo,dMem,dKnown⟩ :=
    enter_decimal (ordinary := ordinary) a c initial current start finish cursor available rest ready digit
  rcases ready with ⟨live,originInv,flags,initialBounds,endRead,inside,nonspace,noncomment,todo⟩
  have digitAtEntry : digitByte (byteAt a d.state.mem cursor) = true := by rw [dMem]; exact digit
  obtain ⟨n,next,flag,numberPath,nLive,nInv,nKnown,nFlag,progress,nextBound,number,nTodo⟩ :=
    number_path (ordinary := ordinary) a d initial current start finish cursor available (commitTasks c.todo)
      dLive dInv dKnown inside digitAtEntry dTodo
  let tail := .stmt kind :: commitTasks c.todo
  obtain ⟨o,overflowPath,oLive,oInv,oKnown,outcome⟩ := overflow_path (ordinary := ordinary) a helpers admit n initial current
    start finish cursor next available flag tail nLive nInv nKnown nFlag number nTodo
  rcases outcome with normal | failed
  · have kindRun : stableExec a o.state.mem [] kind =
        .ok ([("kind@1773",u32 2),("$assignmentRhs207",u32 2)],.normal) := by
      change execControl _ _ _ _ _ _ = _; number_cert
    obtain ⟨k,kindPath,kLive,kInv,kTodo,kFrame,kEffect,kAgree⟩ := stable_stage (ordinary := ordinary) a o initial current
      start finish next available oLive oInv normal (by intro nv member; cases member) kindRun
    have kKnown := preserved_inputs kFrame kEffect oKnown token_stable_names
    have kindRead : k.frame.read k.state "kind@1773" = .ok (u32 2) :=
      kAgree _ _ (by simp [Symbolic.read,Option.toExcept])
    have prefix_ : TokenPrefix a k current.ntok := by
      rcases kInv with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,prefix_,_⟩
      exact prefix_
    have candidate : Candidate a c k initial current start finish cursor next available 2 current.depth := by
      refine ⟨originInv,flags.1,initialBounds,kLive,kInv.1,kInv.2.1,kInv.2.2.1,prefix_,
        progress,nextBound,by decide,Nat.le_succ _,?_⟩
      change Inputs k (current.values "s@1319" ++
        [("i@1393",u64 next),("begin@1610",u64 cursor),("kind@1773",u32 2),
          ("end@1289",u64 finish),("bad_col@1360",u32 (cursor-initial.base+1))])
      intro nv member
      rcases List.mem_append.mp member with member | member
      · exact invariant_inputs kInv nv (List.mem_append_left _ member)
      · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
        · exact kindRead
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
        · exact kKnown _ (by simp [tokenEnv,numberEnv])
    obtain ⟨u,committed,uInv,uFlags,uEnd,uTodo⟩ := commit c k current cursor next 2 current.depth rest candidate (by simpa only [todo] using kTodo)
    refine ⟨u,entryPath.trans (numberPath.trans (overflowPath.trans (kindPath.trans committed))),Or.inr ?_⟩
    exact ⟨completedToken current 2 current.depth,next,uInv,uFlags,uEnd,uTodo,progress⟩
  · refine ⟨o,entryPath.trans (numberPath.trans overflowPath),Or.inl ?_⟩
    exact ⟨current,next,3,[.lit (u32 3)],tail,oInv,flags.1,by decide,by decide,failed,rfl⟩


#print axioms overflow_path
#print axioms covered
end S4Shape.Callee.ScanCoverage.Decimal
