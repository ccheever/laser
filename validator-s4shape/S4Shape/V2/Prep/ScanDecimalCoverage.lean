import S4Shape.V2.Prep.ScanCheckedCoverage
import Validator.Showcase.LexerCore.ScanDecimal.Step

-- @ref LLP 0002.003#118-s4-the-route — retain prefix coverage while reusing S3's actual decimal dispatch, mantissa/fraction/exponent and overflow argument executions.
namespace S4Shape.Callee.ScanCoverage.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic ScanDecimal
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {initial current : LexState}
  {start finish cursor next available : Nat} {ro : List Name} {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary
attribute [local simp] stableKeep Scan.scanKeep

 theorem split_seq {x y : Stmt} (live : LiveFrame LaserFragment.fn_934 c)
    (pending : c.todo = .stmt (.seq x y) :: tail) :
    Path accept a initial start finish c {c with todo := .stmt x :: .stmt y :: tail} := by
  apply Path.todoStep ordinary a live
  rw [←Split.restore_todo pending]
  rfl

 theorem number_stage (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (pending : c.todo = .stmt stmt :: tail) (inputs : Inputs c e)
    (run : numberExec a c.state.mem e stmt = .ok (e',.normal)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.todo = tail ∧ t.frame = c.frame ∧ ReadEffect numberKeep c.frame c.state t.state ∧
      Agrees t.frame t.state e' := by
  obtain ⟨t,path,live,todo,frame,effect,agree⟩ := ScanDecimal.number_stage live src pending inputs run
  exact ⟨t,Path.of_noAllocation ordinary path effect.1.1,live,todo,frame,effect,agree⟩

 theorem finite_stage (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (pending : c.todo = .stmt stmt :: tail) (inputs : Inputs c e)
    (run : execControl (controlReadAtom LaserFragment.fn_934.locals ro (Scan.sourceLengths a)
        (byteFetch "b" a.source (a.n+64) c.state.mem)) LaserFragment.fn_934.locals ro
        (Scan.sourceLengths a) e stmt = .ok (e',.normal))
    (names : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ ro) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.todo = tail ∧ t.frame = c.frame ∧ ReadEffect ro c.frame c.state t.state ∧
      Agrees t.frame t.state e' := by
  obtain ⟨t,path,live,todo,frame,effect,agree⟩ := ScanDecimal.finite_stage live src pending inputs run names
  exact ⟨t,Path.of_noAllocation ordinary path effect.1.1,live,todo,frame,effect,agree⟩

 theorem select_stage {prep yes no : Stmt} {cond : Expr} (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (pending : c.todo = .stmt (.ite prep cond yes no) :: tail) (inputs : Inputs c e)
    (run : numberExec a c.state.mem e prep = .ok (e',.normal))
    (flag : Symbolic.eval e' (Scan.sourceLengths a) cond = .ok (.bool selected)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.todo = .stmt (if selected then yes else no) :: tail ∧ t.frame = c.frame ∧
      ReadEffect numberKeep c.frame c.state t.state ∧ Agrees t.frame t.state e' := by
  obtain ⟨t,path,live,todo,frame,effect,agree⟩ := ScanDecimal.select_stage live src pending inputs run flag
  exact ⟨t,Path.of_noAllocation ordinary path effect.1.1,live,todo,frame,effect,agree⟩

 theorem stable_stage (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (pending : c.todo = .stmt stmt :: tail) (inputs : Inputs c e)
    (run : stableExec a c.state.mem e stmt = .ok (e',.normal)) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ t.todo = tail ∧
      t.frame = c.frame ∧ ReadEffect stableKeep c.frame c.state t.state ∧ Agrees t.frame t.state e' := by
  obtain ⟨t,path,live,inv,todo,frame,effect,agree⟩ := ScanDecimal.stable_stage a c initial current start finish cursor available live inv pending inputs run
  exact ⟨t,Path.of_noAllocation ordinary path effect.1.1,live,inv,todo,frame,effect,agree⟩

 theorem prefix_to_right (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task)
    (ready : ScanSplit.BodyReady a initial current start finish cursor available rest c)
    (digit : digitByte (byteAt a c.state.mem cursor) = true) :
    ∃ t, Path accept a initial start finish {c with todo := .stmt Scan.body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      t.todo = .stmt Scan.bodyRightTail :: c.todo ∧ t.state.mem = c.state.mem ∧
      Inputs t [("i@1393",u64 cursor),("end@1289",u64 finish),("begin@1610",u64 cursor),
        ("c@1484",u8 (byteAt a c.state.mem cursor)),
        ("bad_col@1360",u32 (cursor-initial.base+1))] := by
  rcases ready with ⟨live,inv,flags,initialBounds,endRead,inside,nonspace,noncomment,marker⟩
  have bounds := invariant_bounds inv
  have stateInputs : Inputs c (current.values "s@1319") := fun nv member =>
    invariant_inputs inv nv (List.mem_append_left _ member)
  let startConfig := {c with todo := .stmt Scan.body :: c.todo}
  let first := {c with todo := .stmt (.seq preCode Scan.bodyLeftTail) :: .stmt Scan.bodyRightTail :: c.todo}
  have firstPath : Path accept a initial start finish startConfig first :=
    split_seq (ordinary := ordinary) (Split.live_todo live _) rfl
  let entry := {c with todo := .stmt preCode :: .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail :: c.todo}
  have enterPath : Path accept a initial start finish first entry :=
    split_seq (ordinary := ordinary) (Split.live_todo live _) rfl
  have initialInputs : Inputs entry [("i@1393",u64 cursor),("end@1289",u64 finish),("s@1319.base",u64 current.base)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact invariant_inputs inv ("i@1393",u64 cursor) (by simp)
    · exact endRead ("end@1289",u64 finish) (by simp)
    · exact stateInputs ("s@1319.base",u64 current.base) (by simp [LexState.values])
  obtain ⟨fe,frontRun,frontI,frontEnd,frontBegin,frontLhs,frontRhs,frontByte⟩ :=
    front_certificate a c.state.mem cursor current.base finish bounds.2.2.2.1
      (by omega) inside bounds.2.2.1 digit
  have preNames : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ preKeep := by
    intro name member immutable
    rw [Scan.scan_readonly] at member
    have different : name ≠ "bad_col@1360" := by
      intro same; subst name; exact immutable (by simp [scanMutable])
    exact List.mem_filter.mpr ⟨member,by simpa using different⟩
  obtain ⟨f,frontPath,fLive,fTodo,fFrame,fEffect,fAgree⟩ := finite_stage (ordinary := ordinary)
    (initial := initial) (start := start) (finish := finish)
    (c := entry) (Split.live_todo live _) inv.1 rfl initialInputs frontRun preNames
  have fSource : Source a f := Scan.source_of_read inv.1 fFrame fEffect
  have fState := preserved_inputs fFrame fEffect stateInputs (by
    intro nv member
    exact List.mem_filter.mpr ⟨values_names nv member,by
      simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp⟩)
  have columnInputs : Inputs f [("$lhs26",u64 cursor),("$rhs27",u64 current.base)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact fAgree _ _ frontLhs
    · exact fAgree _ _ frontRhs
  obtain ⟨ce,columnRun,columnRead⟩ := column_certificate a f.state.mem cursor current.base (by omega) (by omega)
  have colNames : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ columnKeep := by
    intro name member immutable
    rw [Scan.scan_readonly] at member
    have different : name ≠ "bad_col@1360" := by
      intro same; subst name; exact immutable (by simp [scanMutable])
    apply List.mem_append_left
    apply List.mem_filter.mpr
    exact ⟨List.mem_append_left _ member,by simpa using different⟩
  obtain ⟨t,colPath,tLive,tTodo,tFrame,tEffect,tAgree⟩ := finite_stage (ordinary := ordinary)
    (initial := initial) (start := start) (finish := finish) fLive fSource fTodo columnInputs columnRun colNames
  have fKnown : Inputs f [("i@1393",u64 cursor),("end@1289",u64 finish),("begin@1610",u64 cursor),
      ("c@1484",u8 (byteAt a c.state.mem cursor))] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact fAgree _ _ frontI
    · exact fAgree _ _ frontEnd
    · exact fAgree _ _ frontBegin
    · exact fAgree _ _ frontByte
  have tKnown := preserved_inputs tFrame tEffect fKnown (by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;>
      simp [columnKeep,Scan.Column.keep,Scan.scanKeep,Scan.scanReadonly])
  have tState := preserved_inputs tFrame tEffect fState (by
    intro nv member
    have ro := values_names nv member
    have different : nv.1 ≠ "bad_col@1360" := by
      simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp
    apply List.mem_append_left
    exact List.mem_filter.mpr ⟨List.mem_append_left _ ro,by simpa using different⟩)
  have mem : t.state.mem = c.state.mem := tEffect.1.2.1.trans fEffect.1.2.1
  have init : t.state.initialized = c.state.initialized := tEffect.1.2.2.1.trans fEffect.1.2.2.1
  have newInv : ScanInvariant a t initial current start finish cursor available := by
    apply invariant_at inv (tFrame.trans fFrame) mem init (Nat.le_refl _) bounds.2.1
    · intro nv member
      rcases List.mem_append.mp member with member | member
      · exact tState nv member
      · have eq := List.mem_singleton.mp member; subst nv
        exact tKnown ("i@1393",u64 cursor) (by simp)
    · intro nv member
      have eq := List.mem_singleton.mp member; subst nv
      exact tAgree _ _ columnRead
    · omega
    · omega
  refine ⟨t,firstPath.trans (enterPath.trans (frontPath.trans colPath)),tLive,newInv,tTodo,mem,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  · exact tKnown _ (by simp)
  · exact tKnown _ (by simp)
  · exact tKnown _ (by simp)
  · exact tKnown _ (by simp)
  · simpa only [bounds.2.2.2.2] using tAgree _ _ columnRead

 theorem enter_decimal (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task)
    (ready : ScanSplit.BodyReady a initial current start finish cursor available rest c)
    (digit : digitByte (byteAt a c.state.mem cursor) = true) :
    ∃ t, Path accept a initial start finish {c with todo := .stmt Scan.body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      t.todo = .stmt arm :: ScanSplit.commitTasks c.todo ∧ t.state.mem = c.state.mem ∧
      Inputs t (numberEnv cursor cursor finish ++ [("bad_col@1360",u32 (cursor-initial.base+1))]) := by
  have bounds := invariant_bounds ready.2.1
  obtain ⟨p,prefixPath,pLive,pInv,pTodo,pMem,pKnown⟩ :=
    prefix_to_right (ordinary := ordinary) a c initial current start finish cursor available rest ready digit
  let vendorRest : Stmt := .seq (.seq ScanSplit.route ScanSplit.classification) ScanSplit.increment
  let outer := {p with todo := .stmt (.seq ScanSplit.vendorSetup vendorRest) :: .stmt ScanSplit.emission :: c.todo}
  have outerPath : Path accept a initial start finish p outer := split_seq (ordinary := ordinary) pLive (by
    simpa only [ScanSplit.body_tail_shape,vendorRest] using pTodo)
  let entry := {p with todo := .stmt ScanSplit.vendorSetup :: .stmt vendorRest :: .stmt ScanSplit.emission :: c.todo}
  have entryPath : Path accept a initial start finish outer entry := split_seq (ordinary := ordinary) (Split.live_todo pLive _) rfl
  have vendorInputs : Inputs entry [("c@1484",u8 (byteAt a c.state.mem cursor)),("i@1393",u64 cursor)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact pKnown _ (by simp)
  obtain ⟨ve,vendorRun,vendorRead,vendorByte,vendorI⟩ :=
    vendor_certificate a p.state.mem cursor (byteAt a c.state.mem cursor) (by omega) digit
  obtain ⟨v,vendorPath,vLive,vTodo,vFrame,vEffect,vAgree⟩ := number_stage (ordinary := ordinary)
    (initial := initial) (start := start) (finish := finish)
    (c := entry) (Split.live_todo pLive _) pInv.1 rfl vendorInputs vendorRun
  have vSource : Source a v := Scan.source_of_read pInv.1 vFrame vEffect
  let pair := {v with todo := .stmt (.seq ScanSplit.route ScanSplit.classification) :: .stmt ScanSplit.increment :: .stmt ScanSplit.emission :: c.todo}
  have pairPath : Path accept a initial start finish v pair := split_seq (ordinary := ordinary) vLive vTodo
  let routeEntry := {v with todo := .stmt ScanSplit.route :: ScanSplit.commitTasks c.todo}
  have routePath : Path accept a initial start finish pair routeEntry := split_seq (ordinary := ordinary) (Split.live_todo vLive _) rfl
  have routeInputs : Inputs routeEntry [("c@1484",u8 (byteAt a c.state.mem cursor)),
      ("i@1393",u64 cursor),("vendor@1684",u64 cursor)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact vAgree _ _ vendorByte
    · exact vAgree _ _ vendorI
    · exact vAgree _ _ vendorRead
  obtain ⟨re,routeRun,routeFlag,routeByte,routeI⟩ :=
    identifier_prep_certificate a v.state.mem cursor (byteAt a c.state.mem cursor) (by omega) digit
  obtain ⟨r,selectedPath,rLive,rTodo,rFrame,rEffect,rAgree⟩ := select_stage (ordinary := ordinary)
    (initial := initial) (start := start) (finish := finish)
    (c := routeEntry) (Split.live_todo vLive _) vSource
    (prep := setup ScanSplit.route) (cond := test ScanSplit.route)
    (yes := yes ScanSplit.route) (no := LaserFragment.stmt_934_0) rfl routeInputs routeRun
    (by simpa only [route_test,Symbolic.eval] using routeFlag)
  have rSource : Source a r := Scan.source_of_read vSource rFrame rEffect
  have digitInputs : Inputs r [("c@1484",u8 (byteAt a c.state.mem cursor)),("i@1393",u64 cursor)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact rAgree _ _ routeByte
    · exact rAgree _ _ routeI
  obtain ⟨de,digitRun,digitFlag,digitI⟩ :=
    digit_prep_certificate a r.state.mem cursor (byteAt a c.state.mem cursor) digit
  obtain ⟨t,digitPath,tLive,tTodo,tFrame,tEffect,tAgree⟩ := select_stage (ordinary := ordinary)
    (initial := initial) (start := start) (finish := finish)
    rLive rSource (prep := setup LaserFragment.stmt_934_0) (cond := test LaserFragment.stmt_934_0)
    (yes := arm) (no := otherwise LaserFragment.stmt_934_0) rTodo digitInputs digitRun
    (by simpa only [numeric_test,Symbolic.eval] using digitFlag)
  have vf : v.frame = p.frame := vFrame
  have rf : r.frame = v.frame := rFrame
  have vr : ReadEffect numberKeep v.frame v.state r.state := rEffect
  rw [vf] at vr
  have rt : ReadEffect numberKeep r.frame r.state t.state := tEffect
  rw [rf,vf] at rt
  have combined : ReadEffect numberKeep p.frame p.state t.state := vEffect.trans (vr.trans rt)
  have fullFrame : t.frame = p.frame := tFrame.trans (rFrame.trans vFrame)
  have tInv := invariant_after_read pInv fullFrame combined number_readonly
    (Nat.le_refl _) bounds.2.1 (tAgree _ _ digitI)
  have carry : Inputs p [("begin@1610",u64 cursor),("end@1289",u64 finish),
      ("bad_col@1360",u32 (cursor-initial.base+1))] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact pKnown _ (by simp)
  have finalCarry := preserved_inputs fullFrame combined carry (by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp [numberKeep,Scan.scanReadonly])
  refine ⟨t,prefixPath.trans (outerPath.trans (entryPath.trans (vendorPath.trans
    (pairPath.trans (routePath.trans (selectedPath.trans digitPath)))))),tLive,tInv,tTodo,
    combined.1.2.1.trans pMem,?_⟩
  intro nv member
  simp only [numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl) | rfl
  · exact tAgree _ _ digitI
  · exact finalCarry _ (by simp)
  · exact finalCarry _ (by simp)
  · exact finalCarry _ (by simp)

 theorem number_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish begin available : Nat) (tail : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish begin available)
    (known : Inputs c (tokenEnv begin begin finish initial.base))
    (inside : begin < finish) (digit : digitByte (byteAt a c.state.mem begin) = true)
    (pending : c.todo = .stmt arm :: tail) :
    ∃ t next flag, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish next available ∧
      Inputs t (tokenEnv begin next finish initial.base) ∧
      Inputs t [("exponent@2293",.bool flag)] ∧ begin < next ∧ next ≤ finish ∧
      (flag = true → NumberSlice a t.state.mem begin next) ∧
      t.todo = .stmt overflow :: .stmt kind :: tail := by
  have bounds := invariant_bounds inv
  let wholeEnd := endpoint a c.state.mem begin finish
  let marker := fractionEnd a c.state.mem wholeEnd finish
  have wholeSpec := endpoint_spec a c.state.mem begin finish (by omega)
  have fractionBounds := fraction_bounds a c.state.mem wholeEnd finish wholeSpec.2.1
  have progress := endpoint_progress a c.state.mem begin finish inside digit
  let afterMantissa : Stmt := .seq (.seq exponent overflow) kind
  let first := {c with todo := .stmt mantissa :: .stmt afterMantissa :: tail}
  have enterPath : Path accept a initial start finish c first := split_seq (ordinary := ordinary) live (by
    change c.todo = .stmt (.seq mantissa afterMantissa) :: tail
    exact pending)
  have initialInputs : Inputs first (numberEnv begin begin finish) := fun nv member =>
    known nv (List.mem_append_left _ member)
  obtain ⟨me,mantissaRun,mI,mEnd,mBegin,mFlag⟩ := mantissa_certificate a c.state.mem begin finish
    bounds.2.2.2.1 (by omega) bounds.2.2.1
  obtain ⟨m,mPath,mLive,mTodo,mFrame,mEffect,mAgree⟩ := number_stage (ordinary := ordinary)
    (initial := initial) (start := start) (finish := finish) (c := first)
    (Split.live_todo live _) inv.1 rfl initialInputs mantissaRun
  have mmem : m.state.mem = c.state.mem := mEffect.1.2.1
  have mRead : m.frame.read m.state "i@1393" = .ok (u64 marker) := mAgree _ _ mI
  have mInv := invariant_after_read inv mFrame mEffect number_readonly (by omega) fractionBounds.2 mRead
  have mInputs : Inputs m (("exponent@2293",.bool false)::numberEnv begin marker finish) := by
    intro nv member
    simp only [numberEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact mAgree _ _ mFlag
    · exact mRead
    · exact mAgree _ _ mBegin
    · exact mAgree _ _ mEnd
  let pair := {m with todo := .stmt (.seq exponent overflow) :: .stmt kind :: tail}
  have pairPath : Path accept a initial start finish m pair := split_seq (ordinary := ordinary) mLive mTodo
  let expEntry := {m with todo := .stmt exponent :: .stmt overflow :: .stmt kind :: tail}
  have expPath : Path accept a initial start finish pair expEntry := split_seq (ordinary := ordinary) (Split.live_todo mLive _) rfl
  obtain ⟨ee,expRun,eI,eEnd,eBegin,eFlag⟩ := exponent_certificate a m.state.mem begin marker finish
    bounds.2.2.2.1 fractionBounds.2 bounds.2.2.1
  obtain ⟨t,tPath,tLive,tTodo,tFrame,tEffect,tAgree⟩ := number_stage (ordinary := ordinary)
    (initial := initial) (start := start) (finish := finish) (c := expEntry)
    (Split.live_todo mLive _) mInv.1 rfl mInputs expRun
  let next := numberEnd a c.state.mem marker finish
  let accepted := exponentOK a c.state.mem marker finish
  have newBounds := number_bounds a c.state.mem marker finish fractionBounds.2
  have nextRead : t.frame.read t.state "i@1393" = .ok (u64 next) := by
    have read := tAgree _ _ eI
    simpa only [mmem,next] using read
  have tInv := invariant_after_read mInv tFrame tEffect number_readonly newBounds.1 newBounds.2 nextRead
  have beforeBad : Inputs c [("bad_col@1360",u32 (begin-initial.base+1))] := fun nv member =>
    known nv (List.mem_append_right _ member)
  have mBad := preserved_inputs mFrame mEffect beforeBad (by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    simp [numberKeep,Scan.scanReadonly])
  have tBad := preserved_inputs tFrame tEffect mBad (by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    simp [numberKeep,Scan.scanReadonly])
  have mem : t.state.mem = c.state.mem := tEffect.1.2.1.trans mmem
  refine ⟨t,next,accepted,enterPath.trans (mPath.trans (pairPath.trans (expPath.trans tPath))),
    tLive,tInv,?_,?_,by omega,newBounds.2,?_,tTodo⟩
  · intro nv member
    simp only [tokenEnv,numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl) | member
    · exact nextRead
    · exact tAgree _ _ eBegin
    · exact tAgree _ _ eEnd
    · exact tBad _ (by simpa using member)
  · intro nv member; have eq := List.mem_singleton.mp member; subst nv
    have read := tAgree _ _ eFlag
    simpa only [mmem,accepted] using read
  · intro accept
    rw [mem]
    exact scanned_number_slice a c.state.mem begin finish inside bounds.2.2.1 digit accept

 theorem overflow_to_call (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish begin cursor available : Nat) (tail : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (known : Inputs c (tokenEnv begin cursor finish initial.base))
    (exponentRead : Inputs c [("exponent@2293",.bool true)])
    (pending : c.todo = .stmt overflow :: tail) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Inputs t (tokenEnv begin cursor finish initial.base) ∧ t.state.mem = c.state.mem ∧
      Inputs t [(Scan.numberSite.firstArgument,u64 begin),(Scan.numberSite.lastArgument,u64 cursor)] ∧
      t.todo = .stmt Scan.numberStatement :: .stmt overflowCopy ::
        .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip :: tail := by
  let branches : List Task := .branch (.local "$shortCircuitResult203") (.ret [.lit (u32 3)]) .skip :: tail
  let entry := {c with todo := .stmt overflowPrep :: branches}
  have enter : Path accept a initial start finish c entry := Path.todoStep ordinary a live (by
    rw [←Split.restore_todo pending]; rfl)
  let first := {c with todo := .stmt overflowFirst :: .stmt (.seq overflowSecond overflowLook) :: branches}
  have firstPath : Path accept a initial start finish entry first := split_seq (ordinary := ordinary) (Split.live_todo live _) rfl
  have firstRun : stableExec a c.state.mem [("exponent@2293",.bool true)] overflowFirst =
      .ok ([("$shortCircuitLeft202",.bool true),("exponent@2293",.bool true)],.normal) := by
    change execControl _ _ _ _ _ _ = _; number_cert
  obtain ⟨u,upath,uLive,uInv,uTodo,uFrame,uEffect,uAgree⟩ := stable_stage (ordinary := ordinary) a first initial current
    start finish cursor available (Split.live_todo live _) inv rfl exponentRead firstRun
  have uKnown := preserved_inputs uFrame uEffect known token_stable_names
  let second := {u with todo := .stmt overflowSecond :: .stmt overflowLook :: branches}
  have secondPath : Path accept a initial start finish u second := split_seq (ordinary := ordinary) uLive uTodo
  have leftInput : Inputs second [("$shortCircuitLeft202",.bool true)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact uAgree _ _ (by simp [Symbolic.read,Option.toExcept])
  have secondRun : stableExec a u.state.mem [("$shortCircuitLeft202",.bool true)] overflowSecond =
      .ok ([("$shortCircuitResult203",.bool true),("$shortCircuitLeft202",.bool true)],.normal) := by
    change execControl _ _ _ _ _ _ = _; number_cert
  obtain ⟨v,vpath,vLive,vInv,vTodo,vFrame,vEffect,vAgree⟩ := stable_stage (ordinary := ordinary) a second initial current
    start finish cursor available (Split.live_todo uLive _) uInv rfl leftInput secondRun
  have vKnown := preserved_inputs vFrame vEffect uKnown token_stable_names
  let lookEntry := {v with todo := .stmt .skip :: .branch (.local "$shortCircuitLeft202") overflowCallArm .skip :: branches}
  have lookPath : Path accept a initial start finish v lookEntry := Path.todoStep ordinary a vLive (by
    rw [←Split.restore_todo vTodo]; rfl)
  let lookBranch := {v with todo := .branch (.local "$shortCircuitLeft202") overflowCallArm .skip :: branches}
  have skipPath : Path accept a initial start finish lookEntry lookBranch :=
    Path.todoStep ordinary a (Split.live_todo vLive _) rfl
  let callEntry := {v with todo := .stmt overflowCallArm :: branches}
  have leftRead : v.frame.read v.state "$shortCircuitLeft202" = .ok (.bool true) :=
    vAgree _ _ (by simp [Symbolic.read,List.find?,Option.toExcept])
  have branchPath : Path accept a initial start finish lookBranch callEntry :=
    Path.todoStep ordinary a (Split.live_todo vLive _) (by
      simp [step,perform,evalBool,Showcase.FragmentV1.eval,Value.asBool,leftRead,Bind.bind,Except.bind,Pure.pure,Except.pure,callEntry,lookBranch])
  let argsEntry := {v with todo := .stmt overflowArgs :: .stmt (.seq Scan.numberStatement overflowCopy) :: branches}
  have argsPath : Path accept a initial start finish callEntry argsEntry := split_seq (ordinary := ordinary) (Split.live_todo vLive _) rfl
  have argInputs : Inputs argsEntry (numberEnv begin cursor finish) := fun nv member =>
    vKnown nv (List.mem_append_left _ member)
  have argsRun : stableExec a v.state.mem (numberEnv begin cursor finish) overflowArgs =
      .ok (("$callArgument205",u64 cursor)::("$callArgument204",u64 begin)::numberEnv begin cursor finish,.normal) := by
    change execControl _ _ _ _ _ _ = _; number_cert
  obtain ⟨w,wpath,wLive,wInv,wTodo,wFrame,wEffect,wAgree⟩ := stable_stage (ordinary := ordinary) a argsEntry initial current
    start finish cursor available (Split.live_todo vLive _) vInv rfl argInputs argsRun
  have wKnown := preserved_inputs wFrame wEffect vKnown token_stable_names
  let target := {w with todo := .stmt Scan.numberStatement :: .stmt overflowCopy :: branches}
  have endPath : Path accept a initial start finish w target := split_seq (ordinary := ordinary) wLive wTodo
  refine ⟨target,enter.trans (firstPath.trans (upath.trans (secondPath.trans (vpath.trans
    (lookPath.trans (skipPath.trans (branchPath.trans (argsPath.trans (wpath.trans endPath))))))))),
    Split.live_todo wLive _,wInv,wKnown,wEffect.1.2.1.trans (vEffect.1.2.1.trans uEffect.1.2.1),?_,rfl⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact wAgree _ _ (by simp [Scan.numberSite,Symbolic.read,List.find?,Option.toExcept])
  · exact wAgree _ _ (by simp [Scan.numberSite,Symbolic.read,List.find?,Option.toExcept])


#print axioms enter_decimal
#print axioms number_path
#print axioms overflow_to_call
end S4Shape.Callee.ScanCoverage.Decimal
