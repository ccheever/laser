import S4Shape.V2.Prep.ScanCommitCoverage
import Validator.Showcase.LexerCore.ScanQuotedColor.Step

-- @ref LLP 0002.003#118-s4-the-route — transport S3's call-free and at-only quoted/color executions with prefix coverage.
namespace S4Shape.Callee.ScanCoverage.Quoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {initial current : LexState}
  {start finish cursor next available : Nat} {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

theorem seq_path (live : LiveFrame LaserFragment.fn_934 c)
    (todo : c.todo = .stmt (.seq l r) :: rest) :
    Path accept a initial start finish c {c with todo := .stmt l :: .stmt r :: rest}  := by
  exact Path.of_noAllocation ordinary (ScanSplit.Quoted.seq_path live todo) rfl

theorem enter_test (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c env)
    (run : CoreRules.Symbolic.exec LaserFragment.fn_934.locals routeKeep CoreRules.Symbolic.noLengths env prepCode = .ok (env',none))
    (test : CoreRules.Symbolic.eval env' CoreRules.Symbolic.noLengths conditionCode = .ok (.bool flag))
    (todo : c.todo = .stmt (.ite prepCode conditionCode yesCode noCode) :: rest) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      CoreRules.LocalEffect c.frame routeKeep c.state t.state ∧
      CoreRules.Symbolic.Agrees t.frame t.state env' ∧
      t.todo = .stmt (if flag then yesCode else noCode) :: rest  := by
  obtain ⟨t,path,after,inv,effect,localEffect,agree,todo⟩ := ScanSplit.Quoted.enter_test
    a c initial current start finish cursor available rest live inv input run test todo
  exact ⟨t,Path.of_noAllocation ordinary path localEffect.1,after,inv,effect,localEffect,agree,todo⟩

theorem front_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available byte : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (selected : QuotedColor byte) (byteEq : byteAt a c.state.mem cursor = byte) :
    ∃ t, CoreRules.Checked lexerS3 a front c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("c@1484",u8 byte),("begin@1610",u64 cursor),("$lhs26",u64 cursor),("$rhs27",u64 current.base)]  ∧ Path accept a initial start finish {c with todo := .stmt front :: c.todo} t  := by
  obtain ⟨raw,checked,after,inv,effect,known⟩ := ScanSplit.Quoted.front_checked a {c with todo := []} initial current start finish cursor available byte (Split.live_todo live _) inv endRead inside selected byteEq
  let t := {raw with todo := c.todo}
  have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
  have effect' : Effect LaserFragment.fn_934 c raw (scanWrites a initial start finish) scanMutable :=
    (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have path := checked_no_relevant_path live ordinary
    (show flowCalls notRelevant front = true from by decide +kernel)
    (show prepStmtScoped 1 front = true from by decide +kernel) checked effect'
  have lifted := checked_suffix live checked effect.1
  rw [rawTodo,List.nil_append] at path lifted
  exact ⟨t,lifted,Split.live_todo after _,inv,effect,known,path⟩

theorem column_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (initialBase : initial.base ≤ start)
    (arguments : Inputs c [("$lhs26",u64 cursor),("$rhs27",u64 current.base)])
    (held : Inputs c [("c@1484",u8 byte),("begin@1610",u64 cursor)]) :
    ∃ t, CoreRules.Checked lexerS3 a bodyLeftTail c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ["bad_col@1360"] ∧
      Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] ∧
      Inputs t [("c@1484",u8 byte),("begin@1610",u64 cursor)]  ∧ Path accept a initial start finish {c with todo := .stmt bodyLeftTail :: c.todo} t  := by
  obtain ⟨raw,checked,after,inv,effect,bad,held⟩ := ScanSplit.Quoted.column_checked (byte := byte) a {c with todo := []} initial current start finish cursor available (Split.live_todo live _) inv initialBase arguments held
  let t := {raw with todo := c.todo}
  have rawTodo : raw.todo = [] := by cases checked.segment <;> assumption
  have effect' : Effect LaserFragment.fn_934 c raw (scanWrites a initial start finish) scanMutable :=
    (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp [scanMutable])
  have path := checked_no_relevant_path live ordinary
    (show flowCalls notRelevant bodyLeftTail = true from by decide +kernel)
    (show prepStmtScoped 1 bodyLeftTail = true from by decide +kernel) checked effect'
  have lifted := checked_suffix live checked effect.1
  rw [rawTodo,List.nil_append] at path lifted
  exact ⟨t,lifted,Split.live_todo after _,inv,effect,bad,held,path⟩

theorem front_column (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available byte : Nat) (rest : List Task)
    (ready : BodyReady a initial current start finish cursor available rest c)
    (selected : QuotedColor byte) (byteEq : byteAt a c.state.mem cursor = byte) :
    ∃ t, Path accept a initial start finish {c with todo := .stmt body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Held t byte cursor finish initial.base ∧ t.todo = .stmt bodyRightTail :: c.todo := by
  rcases ready with ⟨live,inv,flags,bounds,endRead,inside,nonspace,noncomment,markerEq⟩
  let d0 := {c with todo := .stmt body :: c.todo}
  let d1 := {c with todo := .stmt (.seq front bodyLeftTail) :: .stmt bodyRightTail :: c.todo}
  have p1 : Path accept a initial start finish d0 d1 := seq_path (ordinary := ordinary) (Split.live_todo live _) (by rfl)
  let d2 := {c with todo := .stmt front :: .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo}
  have p2 : Path accept a initial start finish d1 d2 := seq_path (ordinary := ordinary) (Split.live_todo live _) rfl
  let f := {c with todo := .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo}
  obtain ⟨r,frontPath,liveR,invR,effR,frontReads,pathF⟩ := front_checked (ordinary := ordinary) a f initial current start finish cursor available byte
    (Split.live_todo live _) inv endRead inside selected byteEq
  change Path accept a initial start finish d2 r at pathF
  have endR : Inputs r [("end@1289",u64 finish)] := by
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    exact (effR.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames]) (by simp)).trans
      (endRead ("end@1289",u64 finish) (by simp))
  let col := {r with todo := .stmt bodyRightTail :: c.todo}
  obtain ⟨t,columnPath,liveT,invT,effT,badT,heldT,pathC⟩ := column_checked (ordinary := ordinary) (byte := byte) a col initial current
    start finish cursor available (Split.live_todo liveR _) invR bounds.2
    (fun nv hn => frontReads nv (by simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn; rcases hn with rfl | rfl <;> simp))
    (fun nv hn => frontReads nv (by simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn; rcases hn with rfl | rfl <;> simp))
  have rt : r.todo = .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo := by cases frontPath.segment <;> assumption
  change Path accept a initial start finish {r with todo := .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo} t at pathC
  rw [Split.restore_todo rt] at pathC
  have baseEq : current.base = initial.base := invR.2.2.2.2.2.2.2.2.2.1
  have held : Held t byte cursor finish initial.base := by
    intro nv hn
    simp only [Held,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl
    · exact heldT ("c@1484",u8 byte) (by simp)
    · exact heldT ("begin@1610",u64 cursor) (by simp)
    · exact (effT.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames]) (by simp)).trans
        (endR ("end@1289",u64 finish) (by simp))
    · rw [←baseEq]
      exact badT ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)
  have todo : t.todo = .stmt bodyRightTail :: c.todo := by cases columnPath.segment <;> assumption
  exact ⟨t,p1.trans (p2.trans (pathF.trans pathC)),liveT,invT,held,todo⟩


theorem prefix_route (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available byte : Nat) (rest : List Task)
    (ready : BodyReady a initial current start finish cursor available rest c)
    (selected : QuotedColor byte) (byteEq : byteAt a c.state.mem cursor = byte) :
    ∃ t, Path accept a initial start finish {c with todo := .stmt body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Held t byte cursor finish initial.base ∧
      t.todo = .stmt quoteChoice :: commitTasks (marker finish cursor rest) := by
  have originalTodo := ready.2.2.2.2.2.2.2.2
  obtain ⟨r,p0,l0,i0,h0,t0⟩ := front_column (ordinary := ordinary) a c initial current start finish cursor available byte rest ready selected byteEq
  let r1 : Stmt := .seq vendorSetup (.seq (.seq route classification) increment)
  let r2 : Stmt := .seq (.seq route classification) increment
  let d1 := {r with todo := .stmt r1 :: .stmt emission :: c.todo}
  have q1 : Path accept a initial start finish r d1 := seq_path (ordinary := ordinary) l0 t0
  let d2 := {r with todo := .stmt vendorSetup :: .stmt r2 :: .stmt emission :: c.todo}
  have q2 : Path accept a initial start finish d1 d2 := seq_path (ordinary := ordinary) (Split.live_todo l0 _) rfl
  let v := {r with todo := .stmt r2 :: .stmt emission :: c.todo}
  have arguments : Inputs v (routingEnv byte cursor) := by
    intro nv hn
    simp only [routingEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl
    · exact h0 ("c@1484",u8 byte) (by simp [Held])
    · exact i0.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
  obtain ⟨u,pv,lv,iv,ev,localV,agreeV⟩ := scalar_kept a v vendorSetup initial current
    start finish cursor available (Split.live_todo l0 _) i0 arguments (vendor_run selected)
  have qv : Path accept a initial start finish d2 u :=
    Path.of_noAllocation ordinary (ScanSplit.Quoted.checked_path pv ev (by simp)) localV.1
  have hu : Held u byte cursor finish initial.base := held_of_local h0 ev.1 localV
  have tu : u.todo = .stmt r2 :: .stmt emission :: c.todo := by cases pv.segment <;> assumption
  let d3 := {u with todo := .stmt (.seq route classification) :: .stmt increment :: .stmt emission :: c.todo}
  have q3 : Path accept a initial start finish u d3 := seq_path (ordinary := ordinary) lv tu
  let d4 := {u with todo := .stmt route :: commitTasks c.todo}
  have q4 : Path accept a initial start finish d3 d4 := seq_path (ordinary := ordinary) (Split.live_todo lv _) rfl
  have routeInputs' : Inputs d4 (vendorEnv byte cursor) := by
    apply inputs_of_agrees agreeV
    intro nv hn
    -- The environment has distinct names, so its own supplied reads agree.
    simp only [vendorEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨s,ps,ls,is,es,localS,agreeS,ts⟩ := enter_test (ordinary := ordinary) a d4 initial current start finish cursor available
    (commitTasks c.todo) (Split.live_todo lv _) iv routeInputs'
    (identifier_prep_run selected) (identifier_test selected) (by rfl)
  have hs : Held s byte cursor finish initial.base := held_of_local hu es.1 localS
  have decimalInputs : Inputs s [("c@1484",u8 byte)] := by
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    exact hs ("c@1484",u8 byte) (by simp [Held])
  obtain ⟨t,pt,lt,it,et,localT,agreeT,tt⟩ := enter_test (ordinary := ordinary) a s initial current start finish cursor available
    (commitTasks c.todo) ls is decimalInputs (decimal_prep_run (cursor := cursor) selected) (decimal_test selected)
    (by rw [←decimal_shape]; exact ts)
  refine ⟨t,p0.trans (q1.trans (q2.trans (qv.trans (q3.trans (q4.trans (ps.trans pt)))))),lt,it,
    held_of_local hs et.1 localT,?_⟩
  change t.todo = .stmt quoteChoice :: commitTasks c.todo at tt
  rw [originalTodo] at tt
  exact tt


theorem color_arm_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available byte : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (held : Held c byte cursor finish initial.base) (inside : cursor < finish) :
    ∃ t exit values next, CoreRules.Checked lexerS3 a colorArm c exit values t ∧
      Path accept a initial start finish {c with todo := .stmt colorArm :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish next available ∧
      Held t byte cursor finish initial.base ∧
      ((exit = .normal ∧ values = [] ∧ cursor < next ∧ t.frame.read t.state "kind@1773" = .ok (u32 5)) ∨
        ∃ code, exit = .returned ∧ values = [u32 code] ∧ 3 ≤ code ∧ code ≤ 7) ∧
      (exit = .normal → t.todo = c.todo)  := by
  obtain ⟨raw,exit,values,next,checked,rawPath,after,inv',held',result,normalTodo⟩ :=
    ScanSplit.Quoted.color_arm_checked a helpers {c with todo := []} initial current start finish cursor available byte
      (Split.live_todo live _) inv held inside
  let t := {raw with todo := raw.todo ++ c.todo}
  have effect : Effect LaserFragment.fn_934 c raw (scanWrites a initial start finish) scanMutable := rawPath.effect
  have path := checked_no_relevant_path live ordinary
    (show flowCalls notRelevant colorArm = true from by decide +kernel)
    (show prepStmtScoped 1 colorArm = true from by decide +kernel) checked effect
  have lifted := checked_suffix live checked effect.1
  refine ⟨t,exit,values,next,lifted,path,Split.live_todo after _,inv',held',result,?_⟩
  intro normal
  simp only [t,normalTodo normal,List.nil_append]


#print axioms prefix_route
#print axioms color_arm_checked
end S4Shape.Callee.ScanCoverage.Quoted
