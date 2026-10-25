import Validator.Showcase.LexerCore.RootPhysical.Segments
import Validator.Showcase.LexerCore.RootPhysical.PhysicalSearch
import Validator.Showcase.FragmentV1Rules.Arithmetic32
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[inferred] Finite scalar stages expose their initialized output reads. Their
byte resources come from the caller, including arbitrary unused writable bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — explicit scalar initialization and complete effects.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open RootSplit (Current)
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def Ready (a : EntryInput) (s : LexState) (count : Nat) (xs : Env) (c : Config) : Prop :=
  Current a c s count ∧ Inputs c (("consumed@5293",u64 a.n)::xs)

theorem ready_stable : Stable (Ready a s count xs) := by
  intro c todo h
  exact ⟨⟨h.1.1,Split.live_todo h.1.2.1 todo,h.1.2.2⟩,h.2⟩

theorem ready_env (h : Ready a s count xs c) : Inputs c (xs ++ env a s count) := by
  apply Inputs.join
  · intro nv member; exact h.2 nv (List.mem_cons_of_mem _ member)
  · apply env_inputs h.1
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact h.2 _ (by simp)

theorem scalar_checked (a : EntryInput) (c : Config) (s after : LexState) (count : Nat)
    (xs ys : Env) (stmt : Stmt) (result : Env)
    (ready : Ready a s count xs c) (bounded : after.Bounded a)
    (ntok : after.ntok = s.ntok) (nref : after.nref = s.nref)
    (executed : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a)
      (xs ++ env a s count) stmt = .ok (result,none))
    (lookups : ∀ nv ∈ ys ++ env a after count, Symbolic.read result nv.1 = .ok nv.2) :
    ∃ t, SegmentRun a stmt c .normal t ∧ Ready a after count ys t := by
  rcases ready with ⟨cur,extra⟩
  have live := cur.2.1
  have source := root_source cur.1
  have ready : Ready a s count xs c := ⟨cur,extra⟩
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a stmt c live.shape live.distinct
    (agrees_of_inputs (ready_env ready)) (Scan.source_lengths source) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have outputs : Inputs t (ys ++ env a after count) := inputs_of_agrees agree lookups
  have afterExtras := outputs.append.1
  have afterEnv := outputs.append.2
  have afterReads : Inputs t (after.values "s@5117" ++
      [("count@5214",u64 count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) := by
    intro nv member
    rcases List.mem_append.mp member with state | member
    · exact afterEnv nv (List.mem_append_left _ state)
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> exact afterEnv _ (by simp [env])
  refine ⟨t,SegmentRun.of_local checked frame effect,?_,?_⟩
  · exact ⟨root_buffers_same cur.1 frame effect.2.1 effect.2.2.1,
      live.local frame callers effect,callers.trans cur.2.2.1,bounded,afterReads,
      by simpa only [ntok] using tokenPrefix_of_same_bytes cur.2.2.2.2.2.1 effect.2.1 effect.2.2.1,
      by simpa only [nref] using refusal_same cur.2.2.2.2.2.2 effect.2.1 effect.2.2.1⟩
  · intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact afterEnv _ (by simp [env])
    · exact afterExtras nv member

def raised (s : LexState) : LexState := {s with line := s.line+1}

private theorem line_exec (lengths : Name → EvalM Value) (known : Env) (line base : Nat) (bound : line+1 ≤ 4294967295)
    (rl : Symbolic.read known "s@5117.line" = .ok (u32 line))
    (rb : Symbolic.read known "s@5117.base" = .ok (u64 base)) :
    Symbolic.exec LaserFragment.fn_935.locals rootParams lengths known lineInit =
      .ok ([("physical_end@5453",u64 base),("$initializer50",u64 base),
        ("s@5117.line",u32 (line+1)),("$assignmentRhs49",u32 1),("$compoundPlace48",u32 line)] ++ known,none) := by
  let e1 := ("$compoundPlace48",u32 line)::known
  let e2 := ("$assignmentRhs49",u32 1)::e1
  let e3 := ("s@5117.line",u32 (line+1))::e2
  let e4 := ("$initializer50",u64 base)::e3
  let e5 := ("physical_end@5453",u64 base)::e4
  have comp : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths known
      (.assign "$compoundPlace48" (.local "s@5117.line")) = .ok (e1,none) :=
    pure_assign rl decl0 (by decide) rfl
  have one : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths e1
      (.assign "$assignmentRhs49" (.lit (u32 1))) = .ok (e2,none) :=
    pure_assign rfl decl1 (by decide) rfl
  have r0 : Symbolic.read e2 "$compoundPlace48" = .ok (u32 line) := by simp [e2,e1,Symbolic.read_cons]
  have r1 : Symbolic.read e2 "$assignmentRhs49" = .ok (u32 1) := by simp [e2,Symbolic.read_cons]
  have safe : Symbolic.eval e2 lengths
      (.safe .add .unsigned (.local "$compoundPlace48") (.local "$assignmentRhs49") 0 4294967295) =
      .ok (.bool true) := by
    simp only [Symbolic.eval,r0,r1,Bind.bind,Except.bind]
    rw [show safeResult .add .unsigned (u32 line) (u32 1) 0 4294967295 = .ok true
      from Hoare.safe_u32_add line 1 bound]
    rfl
  have sum : Symbolic.eval e2 lengths
      (.binary .add .unsigned (.local "$compoundPlace48") (.local "$assignmentRhs49")) =
      .ok (u32 (line+1)) := by
    simp only [Symbolic.eval,r0,r1,Bind.bind,Except.bind,u32,unsigned_add]
    exact congrArg Except.ok (congrArg (Value.bits .w32) (BitVec.ofNat_add line 1).symm)
  have guardRun := pure_guard (locals := LaserFragment.fn_935.locals) (readonly := rootParams)
    (site := (⟨"lexer.lsr",205,5,[]⟩ : Site)) (code := "E_OVERFLOW") safe
  have raisedRun : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths e2
      (.assign "s@5117.line" (.binary .add .unsigned (.local "$compoundPlace48") (.local "$assignmentRhs49"))) =
      .ok (e3,none) := pure_assign sum decl2 (by decide) rfl
  have baseRead : Symbolic.read e3 "s@5117.base" = .ok (u64 base) := by
    simp [e3,e2,e1,Symbolic.read_cons,rb]
  have init : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths e3
      (.assign "$initializer50" (.local "s@5117.base")) = .ok (e4,none) :=
    pure_assign baseRead decl3 (by decide) rfl
  have cursor : Symbolic.exec LaserFragment.fn_935.locals rootParams lengths e4
      (.assign "physical_end@5453" (.local "$initializer50")) = .ok (e5,none) :=
    pure_assign rfl decl4 (by decide) rfl
  exact pure_seq (pure_seq comp (pure_seq one guardRun)) (pure_seq raisedRun (pure_seq init cursor))

theorem line_initialization (a : EntryInput) (s : LexState) (count : Nat)
    (lineBound : s.line ≤ s.base) (inside : s.base < a.n) :
    Normal a (Ready a s count []) lineInit
      (Ready a (raised s) count [("physical_end@5453",u64 s.base)]) := by
  intro c ready
  have hn : a.n ≤ 16777214 := ready.1.1.1.1.1
  have bounded : (raised s).Bounded a := by
    rcases ready.1.2.2.2.1 with ⟨tok,refs,depth,line,base,seen,first,second⟩
    exact ⟨tok,refs,depth,by dsimp [raised]; omega,base,seen,first,second⟩
  let initial := env a s count
  let result : Env := [("physical_end@5453",u64 s.base),("$initializer50",u64 s.base),
    ("s@5117.line",u32 (s.line+1)),("$assignmentRhs49",u32 1),("$compoundPlace48",u32 s.line)] ++ initial
  apply scalar_checked a c s (raised s) count [] [("physical_end@5453",u64 s.base)] lineInit result
    ready bounded rfl rfl
  · exact line_exec (Scan.sourceLengths a) initial s.line s.base (by omega)
      (by simp [initial,env,LexState.values,Symbolic.read,Option.toExcept])
      (by simp [initial,env,LexState.values,Symbolic.read,Option.toExcept])
  · simp [result,initial,env,raised,LexState.values,Symbolic.read,Option.toExcept]

def nextValue (a : EntryInput) (finish : Nat) : Nat := if finish < a.n then finish+1 else a.n

private theorem pure_conditional {known middle after : Env} {cond : Expr}
    (first : Symbolic.exec locals readonly lengths known setup = .ok (middle,none))
    (test : Symbolic.eval middle lengths cond = .ok (.bool flag))
    (branch : Symbolic.exec locals readonly lengths middle (if flag then yes else no) = .ok (after,none)) :
    Symbolic.exec locals readonly lengths known (.ite setup cond yes no) = .ok (after,none) := by
  simp only [Symbolic.exec,first,Bind.bind,Except.bind,test,Value.asBool,Pure.pure,Except.pure]
  cases flag <;> exact branch

private theorem next_exec (a : EntryInput) (known : Env) (finish : Nat)
    (hn : a.n ≤ 16777214) (bound : finish ≤ a.n)
    (rf : Symbolic.read known "physical_end@5453" = .ok (u64 finish))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) known nextSetup =
      .ok ((if finish < a.n then
        [("$initializer66",u64 (finish+1)),("$ifResult61",u64 (finish+1)),("$rhs65",u64 1),
         ("$lhs64",u64 finish),("$rhs63",u64 a.n),("$lhs62",u64 finish)]
      else [("$initializer66",u64 a.n),("$ifResult61",u64 a.n),("$rhs63",u64 a.n),("$lhs62",u64 finish)]) ++ known,none) := by
  let e1 := ("$lhs62",u64 finish)::known
  let e2 := ("$rhs63",u64 a.n)::e1
  let e3 := ("$lhs64",u64 finish)::e2
  let e4 := ("$rhs65",u64 1)::e3
  let yesEnv := ("$ifResult61",u64 (finish+1))::e4
  let noEnv := ("$ifResult61",u64 a.n)::e2
  have lhs : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) known
      (.assign "$lhs62" (.local "physical_end@5453")) = .ok (e1,none) := pure_assign rf decl15 (by decide) rfl
  have rhs : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) e1
      (.assign "$rhs63" (.local "n@4773")) = .ok (e2,none) :=
    pure_assign (by simp [e1,Symbolic.eval,Symbolic.read_cons,rn]) decl16 (by decide) rfl
  have prepRun := pure_seq lhs rhs
  have test : Symbolic.eval e2 (Scan.sourceLengths a)
      (.binary .lt .unsigned (.local "$lhs62") (.local "$rhs63")) = .ok (.bool (decide (finish < a.n))) := by
    simp (disch := omega) [Symbolic.eval,Symbolic.read_cons,e2,e1,u64,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have noRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) e2
      (.assign "$ifResult61" (.local "n@4773")) = .ok (noEnv,none) :=
    pure_assign (by simp [e2,e1,Symbolic.eval,Symbolic.read_cons,rn]) decl19 (by decide) rfl
  by_cases inside : finish < a.n
  · have leftRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) e2
        (.assign "$lhs64" (.local "physical_end@5453")) = .ok (e3,none) :=
      pure_assign (by simp [e2,e1,Symbolic.eval,Symbolic.read_cons,rf]) decl17 (by decide) rfl
    have rightRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) e3
        (.assign "$rhs65" (.lit (u64 1))) = .ok (e4,none) := pure_assign rfl decl18 (by decide) rfl
    have safe : Symbolic.eval e4 (Scan.sourceLengths a)
        (.safe .add .unsigned (.local "$lhs64") (.local "$rhs65") 0 9007199254740991) = .ok (.bool true) := by
      simp only [Symbolic.eval]
      have r0 : Symbolic.read e4 "$lhs64" = .ok (u64 finish) := by simp [e4,e3,Symbolic.read_cons]
      have r1 : Symbolic.read e4 "$rhs65" = .ok (u64 1) := by simp [e4,Symbolic.read_cons]
      simp only [r0,r1,Bind.bind,Except.bind]
      rw [show safeResult .add .unsigned (u64 finish) (u64 1) 0 9007199254740991 = .ok true
        from safe_size_add finish 1 (by omega)]
      rfl
    have sum : Symbolic.eval e4 (Scan.sourceLengths a)
        (.binary .add .unsigned (.local "$lhs64") (.local "$rhs65")) = .ok (u64 (finish+1)) := by
      simp only [Symbolic.eval]
      have r0 : Symbolic.read e4 "$lhs64" = .ok (u64 finish) := by simp [e4,e3,Symbolic.read_cons]
      have r1 : Symbolic.read e4 "$rhs65" = .ok (u64 1) := by simp [e4,Symbolic.read_cons]
      simp only [r0,r1,Bind.bind,Except.bind]
      exact size_add_one finish
    have guardRun := pure_guard (locals := LaserFragment.fn_935.locals) (readonly := rootParams)
      (site := (⟨"lexer.lsr",211,7,[]⟩ : Site)) (code := "E_OVERFLOW") safe
    have storeRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) e4
        (.assign "$ifResult61" (.binary .add .unsigned (.local "$lhs64") (.local "$rhs65"))) =
        .ok (yesEnv,none) := pure_assign sum decl19 (by decide) rfl
    have branchRun := pure_seq (pure_seq leftRun rightRun) (pure_seq guardRun storeRun)
    have ifRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) known
        (RootSplit.left nextSetup) = .ok (yesEnv,none) := by
      apply pure_conditional prepRun (by simpa only [inside,decide_true] using test)
      exact branchRun
    have initRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) yesEnv
        (.assign "$initializer66" (.local "$ifResult61")) = .ok (("$initializer66",u64 (finish+1))::yesEnv,none) :=
      pure_assign rfl decl20 (by decide) rfl
    have shape : nextSetup = .seq (RootSplit.left nextSetup)
        (.assign "$initializer66" (.local "$ifResult61")) := rfl
    rw [shape]
    simpa only [inside,↓reduceIte,yesEnv,noEnv,e4,e3,e2,e1,List.cons_append,List.nil_append] using pure_seq ifRun initRun
  · have ifRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) known
        (RootSplit.left nextSetup) = .ok (noEnv,none) := by
      apply pure_conditional prepRun (by simpa only [inside,decide_false] using test)
      exact noRun
    have initRun : Symbolic.exec LaserFragment.fn_935.locals rootParams (Scan.sourceLengths a) noEnv
        (.assign "$initializer66" (.local "$ifResult61")) = .ok (("$initializer66",u64 a.n)::noEnv,none) :=
      pure_assign rfl decl20 (by decide) rfl
    have shape : nextSetup = .seq (RootSplit.left nextSetup)
        (.assign "$initializer66" (.local "$ifResult61")) := rfl
    rw [shape]
    simpa only [inside,↓reduceIte,yesEnv,noEnv,e4,e3,e2,e1,List.cons_append,List.nil_append] using pure_seq ifRun initRun

theorem next_setup (a : EntryInput) (s : LexState) (count finish : Nat) (bound : finish ≤ a.n) :
    Normal a (Ready a s count [("physical_end@5453",u64 finish)]) nextSetup
      (Ready a s count [("physical_end@5453",u64 finish),("$initializer66",u64 (nextValue a finish))]) := by
  intro c ready
  have hn : a.n ≤ 16777214 := ready.1.1.1.1.1
  let xs : Env := [("physical_end@5453",u64 finish)]
  let initial := xs ++ env a s count
  let result : Env :=
    if finish < a.n then
      [("$initializer66",u64 (finish+1)),("$ifResult61",u64 (finish+1)),("$rhs65",u64 1),
       ("$lhs64",u64 finish),("$rhs63",u64 a.n),("$lhs62",u64 finish)] ++ initial
    else [("$initializer66",u64 a.n),("$ifResult61",u64 a.n),("$rhs63",u64 a.n),("$lhs62",u64 finish)] ++ initial
  apply scalar_checked a c s s count xs _ nextSetup result ready ready.1.2.2.2.1 rfl rfl
  · have run := next_exec a initial finish hn bound (by rfl)
      (by simp [initial,xs,env,LexState.values,Symbolic.read,Option.toExcept])
    by_cases inside : finish < a.n <;> simpa only [result,inside,↓reduceIte] using run
  · by_cases inside : finish < a.n <;>
      simp [result,initial,xs,env,LexState.values,nextValue,inside,Symbolic.read,Option.toExcept]

theorem call_setup (a : EntryInput) (s : LexState) (count finish : Nat) :
    Normal a (Ready a s count [("physical_end@5453",u64 finish),("$initializer66",u64 (nextValue a finish))]) callSetup
      (Ready a s count [("next@5638",u64 (nextValue a finish)),("$callArgument67",u64 s.base),
        ("$callArgument68",u64 finish)]) := by
  intro c ready
  let xs : Env := [("physical_end@5453",u64 finish),("$initializer66",u64 (nextValue a finish))]
  let result : Env := [("$callArgument68",u64 finish),("$callArgument67",u64 s.base),
    ("next@5638",u64 (nextValue a finish))] ++ xs ++ env a s count
  apply scalar_checked a c s s count xs _ callSetup result ready ready.1.2.2.2.1 rfl rfl
  · simp [callSetup,Symbolic.exec,Symbolic.eval,Symbolic.read,result,xs,env,LexState.values,
      decl21,decl22,decl23,rootParams,u64,Ty.accepts,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp [result,xs,env,LexState.values,Symbolic.read,Option.toExcept]

theorem end_setup (a : EntryInput) (s : LexState) (count next finish : Nat) :
    Normal a (Ready a s count [("next@5638",u64 next),("$callResult69",u64 finish)]) endSetup
      (Ready a s count [("next@5638",u64 next),("end@5725",u64 finish)]) := by
  intro c ready
  let xs : Env := [("next@5638",u64 next),("$callResult69",u64 finish)]
  let result : Env := [("end@5725",u64 finish),("$initializer70",u64 finish)] ++ xs ++ env a s count
  apply scalar_checked a c s s count xs _ endSetup result ready ready.1.2.2.2.1 rfl rfl
  · simp [endSetup,Symbolic.exec,Symbolic.eval,Symbolic.read,result,xs,env,LexState.values,
      decl25,decl26,rootParams,u64,Ty.accepts,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp [result,xs,env,LexState.values,Symbolic.read,Option.toExcept]

theorem pos_setup (a : EntryInput) (s : LexState) (count next finish : Nat) :
    Normal a (Ready a s count [("next@5638",u64 next),("end@5725",u64 finish)]) posSetup
      (Ready a s count [("next@5638",u64 next),("end@5725",u64 finish),
        ("pos@5780",u64 s.base),("$initializer72",.bool false)]) := by
  intro c ready
  let xs : Env := [("next@5638",u64 next),("end@5725",u64 finish)]
  let result : Env := [("$initializer72",.bool false),("pos@5780",u64 s.base),
    ("$initializer71",u64 s.base)] ++ xs ++ env a s count
  apply scalar_checked a c s s count xs _ posSetup result ready ready.1.2.2.2.1 rfl rfl
  · simp [posSetup,Symbolic.exec,Symbolic.eval,Symbolic.read,result,xs,env,LexState.values,
      decl27,decl28,decl29,rootParams,u64,Ty.accepts,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp [result,xs,env,LexState.values,Symbolic.read,Option.toExcept]

theorem tab_setup (a : EntryInput) (s : LexState) (count next finish : Nat) :
    Normal a (Ready a s count [("next@5638",u64 next),("end@5725",u64 finish),
        ("pos@5780",u64 s.base),("$initializer72",.bool false)]) tabSetup
      (Ready a s count [("next@5638",u64 next),("end@5725",u64 finish),
        ("pos@5780",u64 s.base),("tab@5805",.bool false)]) := by
  intro c ready
  let xs : Env := [("next@5638",u64 next),("end@5725",u64 finish),
    ("pos@5780",u64 s.base),("$initializer72",.bool false)]
  let result : Env := ("tab@5805",.bool false)::(xs ++ env a s count)
  apply scalar_checked a c s s count xs _ tabSetup result ready ready.1.2.2.2.1 rfl rfl
  · simp [tabSetup,Symbolic.exec,Symbolic.eval,Symbolic.read,result,xs,env,LexState.values,
      decl30,rootParams,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp [result,xs,env,LexState.values,Symbolic.read,Option.toExcept]

#print axioms line_initialization
#print axioms next_setup
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
