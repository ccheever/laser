import S4Shape.V2.Prep.ScanCheckedCoverage
import S4Shape.V2.Prep.ScanAdmissions
import Validator.Showcase.LexerCore.ScanIdentPunct.Step

-- @ref LLP 0002.003#118-s4-the-route — add coverage to S3's unchanged scalar and read-only identifier-routing primitives.
namespace S4Shape.Callee.ScanCoverage.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {initial current : LexState}
  {start finish cursor next available : Nat} {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

theorem pure_path (a : EntryInput) (readonly : List Name)
    (protects : ∀ n ∈ keep, n ∈ readonly) (c : Config) (initial : LexState)
    (start finish : Nat) (stmt : Stmt) (rest : List Task) (env env' : CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c) (agree : CoreRules.Symbolic.Agrees c.frame c.state env)
    (todo : c.todo = .stmt stmt :: rest)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_934.locals readonly CoreRules.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.frame = c.frame ∧ CoreRules.LocalEffect c.frame readonly c.state t.state ∧
      CoreRules.Symbolic.Agrees t.frame t.state env' ∧ t.todo = rest  := by
  obtain ⟨t,path,after,frame,effect,agree,todo⟩ := ScanSplit.IdentPunct.pure_path a readonly protects c initial start finish stmt rest env env' live agree todo executed
  exact ⟨t,Path.of_noAllocation ordinary path effect.1,after,frame,effect,agree,todo⟩

theorem select_path (a : EntryInput) (readonly : List Name)
    (protects : ∀ n ∈ keep, n ∈ readonly) (c : Config) (initial : LexState) (start finish : Nat)
    (prep : Stmt) (cond : Expr) (yes no : Stmt) (flag : Bool) (rest : List Task) (env env' : CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c) (agree : CoreRules.Symbolic.Agrees c.frame c.state env)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_934.locals readonly CoreRules.Symbolic.noLengths env prep = .ok (env',none))
    (test : CoreRules.Symbolic.eval env' CoreRules.Symbolic.noLengths cond = .ok (.bool flag)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.frame = c.frame ∧ CoreRules.LocalEffect c.frame readonly c.state t.state ∧
      CoreRules.Symbolic.Agrees t.frame t.state env' ∧ t.todo = .stmt (if flag then yes else no)::rest  := by
  obtain ⟨t,path,after,frame,effect,agree,todo⟩ := ScanSplit.IdentPunct.select_path a readonly protects c initial start finish prep cond yes no flag rest env env' live agree todo executed test
  exact ⟨t,Path.of_noAllocation ordinary path effect.1,after,frame,effect,agree,todo⟩

theorem seq_path (a : EntryInput) (c : Config) (initial : LexState)
    (start finish : Nat) (left right : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (todo : c.todo = .stmt (.seq left right) :: rest) :
    Path accept a initial start finish c { c with todo := .stmt left :: .stmt right :: rest }  := by
  exact Path.of_noAllocation ordinary (ScanSplit.IdentPunct.seq_path a c initial start finish left right rest live todo) rfl

theorem ite_path (a : EntryInput) (c : Config) (initial : LexState) (start finish : Nat)
    (prep : Stmt) (cond : Expr) (yes no : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest) :
    Path accept a initial start finish c { c with todo := .stmt prep::.branch cond yes no::rest }  := by
  exact Path.of_noAllocation ordinary (ScanSplit.IdentPunct.ite_path a c initial start finish prep cond yes no rest live todo) rfl

theorem branch_path (a : EntryInput) (c : Config) (initial : LexState) (start finish : Nat)
    (cond : Expr) (yes no : Stmt) (flag : Bool) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (todo : c.todo = .branch cond yes no::rest)
    (test : evalBool c.frame c.state cond = .ok flag) :
    Path accept a initial start finish c { c with todo := .stmt (if flag then yes else no)::rest }  := by
  exact Path.of_noAllocation ordinary (ScanSplit.IdentPunct.branch_path a c initial start finish cond yes no flag rest live todo test) rfl

theorem look_guard_path (a : EntryInput) (c : Config) (initial : LexState) (start finish index : Nat) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (input : Inputs c [("$index374",u64 index)]) (bound : index < a.n+64)
    (todo : c.todo = .stmt lookGuard::rest) :
    Path accept a initial start finish c { c with todo := rest }  := by
  exact Path.of_noAllocation ordinary (ScanSplit.IdentPunct.look_guard_path a c initial start finish index rest live src input bound todo) rfl

theorem spine_path (a : EntryInput) (readonly : List Name)
    (protects : ∀ n ∈ keep, n ∈ readonly) (initial : LexState) (start finish : Nat)
    (spine : Spine codePrefix tail whole) :
    ∀ (c : Config) (rest : List Task) (env env' : CoreRules.Symbolic.Env),
    LiveFrame LaserFragment.fn_934 c → CoreRules.Symbolic.Agrees c.frame c.state env →
    c.todo = .stmt whole :: rest →
    CoreRules.Symbolic.exec LaserFragment.fn_934.locals readonly CoreRules.Symbolic.noLengths env codePrefix = .ok (env',none) →
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.frame = c.frame ∧ CoreRules.LocalEffect c.frame readonly c.state t.state ∧
      CoreRules.Symbolic.Agrees t.frame t.state env' ∧ t.todo = .stmt tail :: rest := by
  induction spine with
  | last head tail =>
    intro c rest env env' live agree todo executed
    have admin := seq_path (ordinary := ordinary) a c initial start finish head tail rest live todo
    let d := { c with todo := .stmt head :: .stmt tail :: rest }
    obtain ⟨t,path,tLive,frame,effect,tAgree,tTodo⟩ :=
      pure_path (ordinary := ordinary) a readonly protects d initial start finish head (.stmt tail::rest) env env'
        (Split.live_todo live _) agree rfl executed
    exact ⟨t,admin.trans path,tLive,frame,effect,tAgree,tTodo⟩
  | @seq codePrefix tail whole head spine ih =>
    intro c rest env env' live agree todo executed
    rcases CoreRules.Symbolic.bind_ok.mp executed with ⟨⟨env₁,out₁⟩,first,second⟩
    cases out₁ with
    | some vs => simp [Pure.pure,Except.pure] at second
    | none =>
      have admin := seq_path (ordinary := ordinary) a c initial start finish head whole rest live todo
      let d := { c with todo := .stmt head :: .stmt whole :: rest }
      obtain ⟨m,path,mLive,frame,effect,mAgree,mTodo⟩ :=
        pure_path (ordinary := ordinary) a readonly protects d initial start finish head (.stmt whole::rest) env env₁
          (Split.live_todo live _) agree rfl first
      obtain ⟨t,afterPath,tLive,tFrame,tEffect,tAgree,tTodo⟩ := ih m rest env₁ env' mLive mAgree mTodo second
      exact ⟨t,admin.trans (path.trans afterPath),tLive,tFrame.trans frame,
        effect.trans (by simpa only [frame] using tEffect),tAgree,tTodo⟩



theorem route_scalar (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (stmt : Stmt) (rest : List Task) (env env' : CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (inputs : Inputs c env)
    (todo : c.todo = .stmt stmt::rest) (avoid : Avoids extra stmt)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_934.locals scanKeep CoreRules.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad) ∧ CoreRules.Symbolic.Agrees t.frame t.state env' ∧ t.todo = rest := by
  have h := (exec_protect extra scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths stmt avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path (ordinary := ordinary) a ro (protects_extra _) c initial start finish stmt rest
    env env' live (agrees_of_inputs inputs) todo h
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect carry_protected,agree,tTodo⟩


theorem route_select (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (prep : Stmt) (cond : Expr)
    (yes no : Stmt) (flag : Bool) (rest : List Task) (env env' : CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (inputs : Inputs c env)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest) (avoid : Avoids extra prep)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_934.locals scanKeep CoreRules.Symbolic.noLengths env prep = .ok (env',none))
    (test : CoreRules.Symbolic.eval env' CoreRules.Symbolic.noLengths cond = .ok (.bool flag)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad) ∧ CoreRules.Symbolic.Agrees t.frame t.state env' ∧
      t.todo = .stmt (if flag then yes else no)::rest := by
  have h := (exec_protect extra scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths prep avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := select_path (ordinary := ordinary) a ro (protects_extra _) c initial start finish prep cond yes no
    flag rest env env' live (agrees_of_inputs inputs) todo h test
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect carry_protected,agree,tTodo⟩


theorem scalar_carried (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (xs : CoreRules.Symbolic.Env) (stmt : Stmt) (rest : List Task) (env env' : CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad ++ xs)) (inputs : Inputs c env)
    (todo : c.todo = .stmt stmt::rest) (avoid : Avoids (argsExtra xs) stmt)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_934.locals scanKeep CoreRules.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad ++ xs) ∧ CoreRules.Symbolic.Agrees t.frame t.state env' ∧ t.todo = rest := by
  have h := (exec_protect (argsExtra xs) scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths stmt avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path (ordinary := ordinary) a (argsRO xs) (protects_extra _) c initial start finish stmt rest
    env env' live (agrees_of_inputs inputs) todo h
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect args_protected,agree,tTodo⟩


theorem select_carried (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (xs : CoreRules.Symbolic.Env) (prep : Stmt) (cond : Expr)
    (yes no : Stmt) (flag : Bool) (rest : List Task) (env env' : CoreRules.Symbolic.Env)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad ++ xs)) (inputs : Inputs c env)
    (todo : c.todo = .stmt (.ite prep cond yes no)::rest) (avoid : Avoids (argsExtra xs) prep)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_934.locals scanKeep CoreRules.Symbolic.noLengths env prep = .ok (env',none))
    (test : CoreRules.Symbolic.eval env' CoreRules.Symbolic.noLengths cond = .ok (.bool flag)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad ++ xs) ∧ CoreRules.Symbolic.Agrees t.frame t.state env' ∧
      t.todo = .stmt (if flag then yes else no)::rest := by
  have h := (exec_protect (argsExtra xs) scanKeep LaserFragment.fn_934.locals CoreRules.Symbolic.noLengths prep avoid env).trans executed
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := select_path (ordinary := ordinary) a (argsRO xs) (protects_extra _) c initial start finish prep cond yes no
    flag rest env env' live (agrees_of_inputs inputs) todo h test
  exact ⟨t,path,tLive,invariant_local inv frame effect,inputs_local carried frame effect args_protected,agree,tTodo⟩

theorem column_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (initialBase : initial.base ≤ start)
    (arguments : Inputs c [("$lhs26",u64 cursor),("$rhs27",u64 current.base)])
    (carry : Inputs c [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish)])
    (todo : c.todo = .stmt bodyLeftTail::rest) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish),
        ("bad_col@1360",u32 (cursor-initial.base+1))] ∧ t.todo = rest := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,
    seen,depth,ntok,inputs,oldBad,tokPrefix,credit,room,tail⟩
  let ro := Column.keep++["c@1484","begin@1610"]
  have protects : ∀ n ∈ keep, n ∈ ro := by
    intro n hn
    simp [keep,scanReadonly] at hn
    rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [ro,Column.keep,scanKeep,scanReadonly]
  have avoid : Avoids ["c@1484","begin@1610"] bodyLeftTail := by
    simp [Avoids,Column.body_shape,Column.arithmetic_shape,Column.conversion_shape,Column.write_shape]
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  have executed := (exec_protect ["c@1484","begin@1610"] Column.keep LaserFragment.fn_934.locals
    CoreRules.Symbolic.noLengths bodyLeftTail avoid (Column.inputEnv cursor current.base)).trans
      (Column.column_exec _ Column.declarations cursor current.base (by omega) (by omega))
  obtain ⟨t,path,tLive,frame,effect,agree,tTodo⟩ := pure_path (ordinary := ordinary) a ro protects c initial start finish bodyLeftTail rest
    (Column.inputEnv cursor current.base) (Column.outputEnv cursor current.base) live (agrees_of_inputs arguments) todo executed
  have stateInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) :=
    inputs_local inputs frame effect (by
      intro nv hm
      simp [LexState.values] at hm
      rcases hm with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
        simp [ro,Column.keep,scanKeep,scanReadonly])
  have bad : Inputs t [("bad_col@1360",u32 (cursor-current.base+1))] := by
    apply inputs_of_agrees agree
    simp [Column.outputEnv,CoreRules.Symbolic.read_cons]
  have afterCarry := inputs_local carry frame effect (by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl <;> simp [ro,Column.keep,scanKeep,scanReadonly])
  refine ⟨t,path,tLive,?_,?_,tTodo⟩
  · exact ⟨source_of_same_bytes src frame effect.2.1 effect.2.2.1,
      tokens_of_same_bytes tokens frame effect.2.1 effect.2.2.1,
      pool_of_same_bytes pool frame effect.2.1 effect.2.2.1,bounded,ordered,cursorBound,finishBound,nref,line,base,
      seen,depth,ntok,stateInputs,⟨cursor-current.base+1,bad,by omega,by omega⟩,
      tokenPrefix_of_same_bytes tokPrefix effect.2.1 effect.2.2.1,credit,room,tail⟩
  · intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl | rfl
    · exact afterCarry ("c@1484",.bits .w8 byte) (by simp)
    · exact afterCarry ("begin@1610",u64 cursor) (by simp)
    · exact afterCarry ("end@1289",u64 finish) (by simp)
    · simpa only [base] using bad ("bad_col@1360",u32 (cursor-current.base+1)) (by simp)


theorem look_load_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad index : Nat) (byte left : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)])) (input : Inputs c [("$index374",u64 index)])
    (bound : index < a.n+64) (todo : c.todo = .stmt lookLoad::rest) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)]) ∧
      Inputs t [("$loadField375",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 index)))] ∧ t.todo = rest := by
  let loadRO := argsRO [("$callArgument366",.bits .w8 left)]
  let env : CoreRules.Symbolic.Env := [("$index374",u64 index)]
  let env' : CoreRules.Symbolic.Env := ("$loadField375",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 index)))::env
  let fetch := CoreRules.Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have executed : CoreRules.Symbolic.execWith (CoreRules.Symbolic.readAtom LaserFragment.fn_934.locals loadRO (sourceLengths a) fetch)
      LaserFragment.fn_934.locals loadRO (sourceLengths a) env lookLoad = .ok (env',none) := by
    simp [lookLoad_shape,CoreRules.Symbolic.execWith,CoreRules.Symbolic.readAtom,CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,env,env',fetch,
      CoreRules.Symbolic.byteFetch,loadRO,argsRO,argsExtra,extra,scanKeep,scanReadonly,u64,Value.asNat,Ty.accepts,Width.bits,
      Nat.mod_eq_of_lt (show index < 2^64 by omega),bound,BEq.beq,instBEqWidth.beq,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  obtain ⟨t,checked,frame,effect,agree⟩ := CoreRules.Symbolic.execRead_sound lexerS3 a lookLoad { c with todo := rest }
    live.shape live.distinct (agrees_of_inputs input) (source_lengths inv.1) (source_fetch inv.1) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have tTodo : t.todo = rest := by cases checked.segment <;> assumption
  have restricted : CoreRules.ReadEffect scanReadonly c.frame c.state t.state :=
    ⟨effect.1.restrict (by intro n hn; exact List.mem_append_left _ (List.mem_append_left _ hn)),effect.2⟩
  have fullEffect : Effect LaserFragment.fn_934 c t (fun _ => False) :=
    effect_of_read live frame callers (by simpa only [scan_readonly] using restricted)
  have path := Path.of_noAllocation ordinary
    (ScanSplit.IdentPunct.checked_path a c t initial start finish lookLoad rest todo checked fullEffect) effect.1.1
  have localInv := invariant_of_local (t := { t with state := { t.state with accesses := c.state.accesses } })
    inv frame (effect.1.restrict (by intro n hn; exact List.mem_append_left _ hn))
  have localCarry := inputs_local (t := { t with state := { t.state with accesses := c.state.accesses } })
    carried frame effect.1 args_protected
  refine ⟨t,path,Split.live_after live path.effect,localInv,localCarry,?_,tTodo⟩
  apply inputs_of_agrees agree
  simp [env',CoreRules.Symbolic.read_cons]


theorem lookahead_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte left : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (inside : cursor < finish)
    (carried : Inputs c (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)]))
    (todo : c.todo = .stmt punctLook::rest) :
    ∃ t right, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)]) ∧
      Inputs t [("$ifResult367",.bits .w8 right)] ∧
      right = (if cursor+1 < finish then c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) else 0) ∧ t.todo = rest := by
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  let xs : CoreRules.Symbolic.Env := [("$callArgument366",.bits .w8 left)]
  have argsInput : Inputs c (lookInput cursor finish) := by
    intro nv hm; simp only [lookInput,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    · exact carried ("end@1289",u64 finish) (by simp [carry])
  obtain ⟨prepExec,test⟩ := look_prep_exec cursor finish (by omega) (by omega)
  obtain ⟨m,pSelect,mLive,mInv,mCarry,mAgree,mTodo⟩ := select_carried (ordinary := ordinary) a c initial current start finish cursor available bad byte xs
    lookPrep (.binary .lt .unsigned (.local "$lhs370") (.local "$rhs371")) lookYes lookNo (decide (cursor+1 < finish)) rest
    _ _ live inv carried argsInput (by simpa only [punctLook_shape] using todo)
    (by simp [Avoids,argsExtra,extra,xs,lookPrep_shape]) prepExec test
  by_cases nextInside : cursor+1 < finish
  · have p0 := seq_path (ordinary := ordinary) a m initial start finish lookArithmetic lookTail rest mLive
      (by simpa only [nextInside,decide_true,ite_true,lookYes_shape] using mTodo)
    let m0 := { m with todo := .stmt lookArithmetic::.stmt lookTail::rest }
    have iInput : Inputs m0 [("i@1393",u64 cursor)] := by
      intro nv hm; simp only [List.mem_singleton] at hm; subst nv
      exact mInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    obtain ⟨q,pArithmetic,qLive,qInv,qCarry,qAgree,qTodo⟩ := scalar_carried (ordinary := ordinary) a m0 initial current start finish cursor available bad byte xs
      lookArithmetic (.stmt lookTail::rest) _ _ (Split.live_todo mLive _) mInv mCarry iInput rfl
      (by simp [Avoids,argsExtra,extra,xs,lookArithmetic_shape]) (look_arithmetic_exec cursor (by omega))
    have p1 := seq_path (ordinary := ordinary) a q initial start finish lookIndexGuard lookLoadCopy rest qLive
      (by simpa only [lookTail_shape] using qTodo)
    let q0 := { q with todo := .stmt lookIndexGuard::.stmt lookLoadCopy::rest }
    have p2 := seq_path (ordinary := ordinary) a q0 initial start finish lookIndex lookGuard (.stmt lookLoadCopy::rest) (Split.live_todo qLive _)
      (by rw [←lookIndexGuard_shape])
    let q1 := { q with todo := .stmt lookIndex::.stmt lookGuard::.stmt lookLoadCopy::rest }
    have indexInput : Inputs q1 [("$lhs372",u64 cursor),("$rhs373",u64 1)] := by
      apply inputs_of_agrees qAgree
      simp [lookArithmeticEnv,CoreRules.Symbolic.read_cons]
    obtain ⟨env,exec,has⟩ := look_index_exec cursor
    obtain ⟨r,pIndex,rLive,rInv,rCarry,rAgree,rTodo⟩ := scalar_carried (ordinary := ordinary) a q1 initial current start finish cursor available bad byte xs
      lookIndex (.stmt lookGuard::.stmt lookLoadCopy::rest) _ env (Split.live_todo qLive _) qInv qCarry indexInput rfl
      (by simp [Avoids,argsExtra,extra,xs,lookIndex_shape]) exec
    have indexRead := inputs_of_agrees rAgree has
    have pGuard := look_guard_path (ordinary := ordinary) a r initial start finish (cursor+1) (.stmt lookLoadCopy::rest)
      rLive rInv.1 indexRead (by omega) rTodo
    let r0 := { r with todo := .stmt lookLoadCopy::rest }
    have p3 := seq_path (ordinary := ordinary) a r0 initial start finish lookLoad lookCopy rest (Split.live_todo rLive _)
      (by rw [←lookLoadCopy_shape])
    let r1 := { r with todo := .stmt lookLoad::.stmt lookCopy::rest }
    have prefixPath := pSelect.trans p0
    have prefixPath := prefixPath.trans pArithmetic
    have prefixPath := prefixPath.trans p1
    have prefixPath := prefixPath.trans p2
    have prefixPath := prefixPath.trans pIndex
    have prefixPath := prefixPath.trans pGuard
    have prefixPath := prefixPath.trans p3
    obtain ⟨k,pLoad,kLive,kInv,kCarry,kRead,kTodo⟩ := look_load_path (ordinary := ordinary) a r1 initial current start finish cursor available bad (cursor+1)
      byte left (.stmt lookCopy::rest) (Split.live_todo rLive _) rInv rCarry indexRead (by omega) rfl
    let right := c.state.mem (a.source+BitVec.ofNat 64 (cursor+1))
    have physical : r1.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = right := by
      apply BitVec.eq_of_toNat_eq
      exact ScanSplit.IdentPunct.path_byte inv.1 prefixPath.forget (cursor+1) (by omega)
    have copiedInput : Inputs k [("$loadField375",.bits .w8 right)] := by simpa only [physical] using kRead
    obtain ⟨env',exec',has'⟩ := look_copy_exec right
    obtain ⟨t,pCopy,tLive,tInv,tCarry,tAgree,tTodo⟩ := scalar_carried (ordinary := ordinary) a k initial current start finish cursor available bad byte xs
      lookCopy rest _ env' kLive kInv kCarry copiedInput kTodo (by simp [Avoids,argsExtra,extra,xs,lookCopy_shape]) exec'
    exact ⟨t,right,prefixPath.trans (pLoad.trans pCopy),tLive,tInv,tCarry,inputs_of_agrees tAgree has',
      by simp only [nextInside,ite_true,right],tTodo⟩
  · obtain ⟨env,exec,has⟩ := look_no_exec
    have noneInputs : Inputs m [] := by intro nv hm; cases hm
    obtain ⟨t,path,tLive,tInv,tCarry,tAgree,tTodo⟩ := scalar_carried (ordinary := ordinary) a m initial current start finish cursor available bad byte xs
      lookNo rest [] env mLive mInv mCarry noneInputs
      (by simpa only [nextInside,decide_false,Bool.false_eq_true,ite_false] using mTodo)
      (by simp [Avoids,argsExtra,extra,xs,lookNo_shape]) exec
    exact ⟨t,0,pSelect.trans path,tLive,tInv,tCarry,inputs_of_agrees tAgree has,
      by simp only [nextInside,ite_false],tTodo⟩



#print axioms lookahead_path
end S4Shape.Callee.ScanCoverage.Ident
