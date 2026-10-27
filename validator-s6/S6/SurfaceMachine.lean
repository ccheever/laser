import S6.SurfaceRuntime

/-!
[inferred] A construct-based small-step semantics for the complete frozen surface.
Calls lend roots in argument order. Scalar/record copy-out models Pilot's shared
places, including on traps; callee locals never escape. No rule names a function.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — full S6 surface execution.
[observed] Defining implementation: Pilot eval/call.rs:360–587,625–719;
eval/expr.rs:296–330,367–451,565–600,793–911; eval/stmt.rs:273–284.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1

inductive Flow where
  | normal | returned (value : Val) | breakLoop | continueLoop
  deriving Repr

inductive Control where
  | statements (body : List Stmt)
  | expression (value : Expr)
  | value (value : Val)
  | flow (flow : Flow)
  | failed (error : Error)

inductive UnaryAction where
  | unary (op : Unary) | cast (kind : IntTy) | unwrap | isNone | someSize | tryU32
  | select (field : String)

/-- Continuations retain evaluated operands and captured range bounds. -/
inductive Kont where
  | binding (name : String) (mutable_ : Bool) (rest : List Stmt)
  | placeIndex (buffer field : String) (op : Option Op) (rhs : Expr) (rest : List Stmt)
  | assignment (target : Target) (op : Option Op) (lhs : Val) (rest : List Stmt)
  | discard (rest : List Stmt)
  | returnValue
  | assertion (rest : List Stmt)
  | branch (yes no rest : List Stmt)
  | whileInvariant (condition : Expr) (invariants remaining : List Expr) (rank : Expr)
      (body rest : List Stmt) (previous : Option Int) (flow : Flow)
  | whileTest (condition : Expr) (invariants : List Expr) (rank : Expr)
      (body rest : List Stmt) (previous : Option Int)
  | whileRank (condition : Expr) (invariants : List Expr) (rank : Expr)
      (body rest : List Stmt) (previous : Option Int)
  | whileBody (condition : Expr) (invariants : List Expr) (rank : Expr)
      (body rest : List Stmt) (previous : Option Int)
  | rangeLo (name : String) (hi : Expr) (body rest : List Stmt)
  | rangeHi (name : String) (lo : Val) (body rest : List Stmt)
  | rangeBody (name : String) (kind : IntTy) (cursor limit : Int)
      (old : Option Val) (body rest : List Stmt)
  | unary (op : UnaryAction)
  | binaryLeft (op : Op) (rhs : Expr)
  | binaryRight (op : Op) (lhs : Val)
  | conditional (yes no : Expr)
  | index (buffer : String) (field : Option String) (whole : Bool)
  | matchNat (arms : List (Option Nat × Expr))
  | recordField (name : String) (done_ : List (String × Val)) (rest : List (String × Expr × Bool))
  | argument (fn : Function) (param : Param) (actual : Expr)
      (params : List Param) (args : List Expr) (bindings : List (String × Val))
      (copies : List (String × String)) (reservations : List (String × Bool)) (loans : List String)
  | callReturn (caller : Context) (copies : List (String × String)) (loans readonly : List String)

structure Machine where
  control : Control
  context : Context
  stack : List Kont := []
  localLoans : List String := []
  readonly : List String := []

/-- Scalar/record root loans are separate from buffer regions, so arbitrary
region names cannot collide with local binding names. -/
def machineRead (c : Context) (loans : List String) (n : String) : EvalM Val := do
  if loans.contains n then throw (.trap "E_ACCESS_CONFLICT")
  c.read n

/-- Default scalar and record arguments are copies. Buffer defaults are read
borrows. An inout root is reserved before evaluating the next argument. -/
def prepareArgument (c : Context) (loans readonly : List String) (param : Param) (arg : Expr) (v : Val) :
    EvalM (Val × Option String × List (String × Bool) × List String) := do
  match v with
  | .buffer b =>
    if param.inout_ && (!b.writable || c.reservations.any (fun r => r.1 == b.region)) then
      throw (.trap "E_ACCESS_CONFLICT")
    if param.inout_ then
      if arg.root?.isNone then throw (.invalid "inout requires a named root")
    pure (.buffer { b with writable := param.inout_ && b.writable }, none,
      (b.region,param.inout_) :: c.reservations,loans)
  | _ =>
    if param.inout_ then
      match arg.root? with
      | some n =>
        if loans.contains n || readonly.contains n then throw (.trap "E_ACCESS_CONFLICT")
        pure (v,some n,c.reservations,n :: loans)
      | none => throw (.invalid "inout requires a named root")
    else pure (v,none,c.reservations,loans)

/-- Copy-outs use parameter order. Aliased mutable roots were rejected before
entry. Copy-out also runs when unwinding a trap, matching shared Pilot places. -/
def copyOut (caller callee : Context) (copies : List (String × String)) : EvalM Context := do
  copies.foldlM (fun c (param,root) => do
    let v ← callee.read param
    pure (c.set root v)) (callExit caller callee)

def restoreLocal (c : Context) (name : String) (old : Option Val) : Context :=
  match old with
  | some v => c.set name v
  | none => { c with locals := c.locals.filter (·.1 != name) }

def Machine.next (m : Machine) (control : Control) : Machine := {m with control := control}
def Machine.push (m : Machine) (k : Kont) (e : Expr) : Machine :=
  {m with control := .expression e, stack := k :: m.stack}

def applyUnary (op : UnaryAction) (v : Val) : EvalM Val := do
  match op with
  | .unary op => unaryValue op v
  | .cast k => checkedInt k (← v.asInt)
  | .unwrap => unwrapValue v
  | .isNone => isNoneValue v
  | .select f => getField v f
  | .someSize =>
    match v with
    | .scalar .size (.bits .w64 n) => pure (.optionSize (some n))
    | _ => throw (.invalid "Some requires size")
  | .tryU32 =>
    let n ← v.asInt
    pure (.option32 (if 0 ≤ n ∧ n ≤ IntTy.u32.max then some (BitVec.ofInt 32 n) else none))

def Machine.accept (m : Machine) (v : EvalM Val) : Machine :=
  match v with | .ok v => m.next (.value v) | .error e => m.next (.failed e)

def beginArguments (m : Machine) (fn : Function) (params : List Param) (args : List Expr)
    (bindings : List (String × Val)) (copies : List (String × String))
    (reservations : List (String × Bool)) (loans : List String) : Machine :=
  match params,args with
  | [],[] =>
    let caller := {m.context with reservations := reservations}
    {control := .statements fn.body, context := callEntry caller bindings,
      stack := .callReturn caller copies loans m.readonly :: m.stack,
      readonly := (fn.params.filter (fun p => !p.inout_)).map (·.name)}
  | param :: params,arg :: args =>
    m.push (.argument fn param arg params args bindings copies reservations loans) arg
  | _,_ => m.next (.failed (.invalid "call arity"))

def beginRange (m : Machine) (name : String) (kind : IntTy) (lo hi : Int)
    (old : Option Val) (body rest : List Stmt) : Machine :=
  if lo < hi then
    match checkedInt kind lo with
    | .error e => m.next (.failed e)
    | .ok v => {m with control := .statements body, context := m.context.set name v, stack := .rangeBody name kind lo hi old body rest :: m.stack}
  else {m with control := .statements rest, context := restoreLocal m.context name old}

/-- Capture the old compound value before evaluating the RHS. Target checking
is already complete. No expression-depth limit is part of source meaning. -/
def prepareAssignment (m : Machine) (dst : Target) (op : Option Op)
    (rhs : Expr) (rest : List Stmt) : Machine :=
  let lhs := if op.isSome then dst.read m.context else .ok .unit
  match lhs with
  | .error e => m.next (.failed e)
  | .ok lhs => m.push (.assignment dst op lhs rest) rhs

/-- Invariants run in written order. A body break checks them before leaving;
returns and traps bypass them. The previous rank belongs to this loop instance.
Pilot eval/expr.rs:422–451 and eval/specification.rs:8–34. -/
def afterInvariants (m : Machine) (condition : Expr) (invariants : List Expr) (rank : Expr)
    (body rest : List Stmt) (previous : Option Int) (flow : Flow) : Machine :=
  match flow with
  | .breakLoop => m.next (.statements rest)
  | _ => m.push (.whileTest condition invariants rank body rest previous) condition

def beginInvariants (m : Machine) (condition : Expr) (invariants remaining : List Expr) (rank : Expr)
    (body rest : List Stmt) (previous : Option Int) (flow : Flow) : Machine :=
  match remaining with
  | [] => afterInvariants m condition invariants rank body rest previous flow
  | clause :: remaining => m.push
      (.whileInvariant condition invariants remaining rank body rest previous flow) clause

/-- One generic source transition. No fuel is used here. -/
def machineStep (layouts : List Layout) (p : Program) (m : Machine) : Machine := Id.run do
  let c := m.context
  match m.control with
  | .statements [] => return m.next (.flow .normal)
  | .statements (stmt :: rest) =>
    match stmt with
    | .letMut n e => return m.push (.binding n true rest) e
    | .binding mutable_ n _ e => return m.push (.binding n mutable_ rest) e
    | .set pl e | .addAssign pl e | .subAssign pl e =>
      let root := match pl with | .local n | .field n _ => some n | _ => none
      if root.any (fun n => m.readonly.contains n || m.localLoans.contains n) then
        return m.next (.failed (.trap "E_ACCESS_CONFLICT"))
      let op := match stmt with | .addAssign .. => some Op.add | .subAssign .. => some Op.sub | _ => none
      match pl with
      | .local n => return prepareAssignment m (.local n) op e rest
      | .field r f =>
        match (do getField (← machineRead c m.localLoans r) f) with
        | .error error => return m.next (.failed error)
        | .ok _ => return prepareAssignment m (.field r f) op e rest
      | .element b i f => return m.push (.placeIndex b f op e rest) i
    | .assert_ e => return m.push (.assertion rest) e
    | .invoke n args => return m.push (.discard rest) (.call n args)
    | .earlyReturn e => return m.push .returnValue e
    | .result e =>
      if rest.isEmpty then return m.push .returnValue e
      else return m.next (.failed (.invalid "nonfinal tail expression"))
    | .breakLoop => return m.next (.flow .breakLoop)
    | .continueLoop => return m.next (.flow .continueLoop)
    | .branch e yes no => return m.push (.branch yes no rest) e
    | .elseIf e yes next => return m.push (.branch yes [next] rest) e
    | .loop e inv rank body => return beginInvariants m e [inv] [inv] rank body rest none .normal
    | .annotatedLoop e inv rank body => return beginInvariants m e inv inv rank body rest none .normal
    | .forRange n lo hi body => return m.push (.rangeLo n hi body rest) lo
  | .expression e =>
    match e with
    | .var n => return m.accept (machineRead c m.localLoans n)
    | .num k n => return m.accept (if n ≤ k.max then .ok (Val.nat k n) else .error (.trap "E_OVERFLOW"))
    | .boolean b => return m.next (.value (.bool b))
    | .field r f => return m.accept (do getField (← machineRead c m.localLoans r) f)
    | .len b => return m.accept (do
        let v ← machineRead c m.localLoans b
        match v with
        | .buffer b => checkedInt .size b.length
        | _ => throw (.invalid "expected buffer"))
    | .index b i => return m.push (.index b (some "value") false) i
    | .element b i f => return m.push (.index b (some f) false) i
    | .recordIndex b i => return m.push (.index b none true) i
    | .select e f => return m.push (.unary (.select f)) e
    | .someSize e => return m.push (.unary .someSize) e
    | .noneSize => return m.next (.value (.optionSize none))
    | .unary .neg (.num k n) => return m.accept (checkedInt k (-(n : Int)))
    | .unary op e => return m.push (.unary (.unary op)) e
    | .cast e k => return m.push (.unary (.cast k)) e
    | .isNone e => return m.push (.unary .isNone) e
    | .unwrap e => return m.push (.unary .unwrap) e
    | .tryU32 e => return m.push (.unary .tryU32) e
    | .group e | .newline e => return m.next (.expression e)
    | .binary op lhs rhs => return m.push (.binaryLeft op rhs) lhs
    | .conditional test yes no => return m.push (.conditional yes no) test
    | .matchNat e arms => return m.push (.matchNat arms) e
    | .record _ [] => return m.next (.value (.record []))
    | .record _ ((n,e,pun) :: fs) => return m.push (.recordField n [] fs) (if pun then .var n else e)
    | .call n args =>
      match p.find? (·.name == n) with
      | none => return m.next (.failed (.invalid "unknown source function"))
      | some fn => return beginArguments m fn fn.params args [] [] c.reservations m.localLoans
  | .value v =>
    match m.stack with
    | [] => return m
    | k :: ks =>
      let m := {m with stack := ks}
      match k with
      | .binding n mutable_ rest => return {m with control := .statements rest, context := c.set n v, readonly := if mutable_ then m.readonly.filter (· != n) else n :: m.readonly.filter (· != n)}
      | .placeIndex b f op rhs rest =>
        match (do
          let i ← lift v.asNat
          let (buf,fld,addr) ← address layouts c b i f true
          if op.isSome then discard (address layouts c b i f false)
          pure (Target.memory buf fld addr)) with
        | .error error => return m.next (.failed error)
        | .ok dst => return prepareAssignment m dst op rhs rest
      | .assignment dst op lhs rest =>
        let value := match op with | none => .ok v | some op => checkedBinary op lhs v
        match value >>= dst.write c with
        | .error e => return m.next (.failed e)
        | .ok c => return {m with control := .statements rest, context := c}
      | .discard rest =>
        match v with
        | .unit => return m.next (.statements rest)
        | _ => return m.next (.failed (.invalid "nonunit statement call"))
      | .returnValue => return m.next (.flow (.returned v))
      | .assertion rest =>
        match v.asBool with
        | .ok true => return m.next (.statements rest)
        | .ok false => return m.next (.failed (.trap "E_ASSERT_FAILED"))
        | .error e => return m.next (.failed (.invalid e))
      | .branch yes no rest =>
        match v.asBool with
        | .ok b => return m.next (.statements ((if b then yes else no) ++ rest))
        | .error e => return m.next (.failed (.invalid e))
      | .whileInvariant e inv remaining rank body rest previous flow =>
        match v.asBool with
        | .ok true => return beginInvariants m e inv remaining rank body rest previous flow
        | .ok false => return m.next (.failed (.trap "E_INVARIANT_FAILED"))
        | .error e => return m.next (.failed (.invalid e))
      | .whileTest e inv rank body rest previous =>
        match v.asBool with
        | .ok true => return m.push (.whileRank e inv rank body rest previous) rank
        | .ok false => return m.next (.statements rest)
        | .error e => return m.next (.failed (.invalid e))
      | .whileRank e inv rank body rest previous =>
        match v.asInt with
        | .ok current =>
          if current < 0 || previous.any (fun old => current >= old) then
            return m.next (.failed (.trap "E_DECREASES_FAILED"))
          return {m with control := .statements body, stack := .whileBody e inv rank body rest (some current) :: ks}
        | .error e => return m.next (.failed e)
      | .rangeLo n hi body rest => return m.push (.rangeHi n v body rest) hi
      | .rangeHi n lo body rest =>
        match lo,v,lo.asInt,v.asInt with
        | .scalar kind _,.scalar kind' _,.ok lo,.ok hi =>
          if kind != kind' then return m.next (.failed (.invalid "range kind mismatch"))
          return beginRange m n kind lo hi ((c.locals.find? (·.1 == n)).map Prod.snd) body rest
        | _,_,_,_ => return m.next (.failed (.invalid "range bounds"))
      | .unary op => return m.accept (applyUnary op v)
      | .binaryLeft op rhs =>
        if op == .andThen || op == .orElse then
          match v.asBool with
          | .ok b =>
            if (op == .andThen && !b) || (op == .orElse && b) then return m.next (.value (.bool b))
            return m.push (.binaryRight op v) rhs
          | .error e => return m.next (.failed (.invalid e))
        return m.push (.binaryRight op v) rhs
      | .binaryRight op lhs =>
        if op == .andThen || op == .orElse then return m.accept (do pure (.bool (← lift v.asBool)))
        return m.accept (checkedBinary op lhs v)
      | .conditional yes no =>
        match v.asBool with
        | .ok b => return m.next (.expression (if b then yes else no))
        | .error e => return m.next (.failed (.invalid e))
      | .index b f whole => return m.accept (do
          let i ← lift v.asNat
          if whole then readRecord layouts c b i else readField layouts c b i (f.getD "value"))
      | .matchNat arms =>
        match v.asNat with
        | .error e => return m.next (.failed (.invalid e))
        | .ok n =>
          match arms.find? (fun a => a.1.isNone || a.1 == some n) with
          | none => return m.next (.failed (.trap "E_NONEXHAUSTIVE_MATCH"))
          | some (_,e) => return m.next (.expression e)
      | .recordField n done_ fs =>
        let done_ := done_ ++ [(n,v)]
        match fs with
        | [] => return m.next (.value (.record done_))
        | (n,e,pun) :: fs => return m.push (.recordField n done_ fs) (if pun then .var n else e)
      | .argument fn param actual params args bindings copies reservations loans =>
        match prepareArgument c m.localLoans m.readonly param actual v with
        | .error e => return {m with control := .failed e, context := {c with reservations := reservations}, localLoans := loans}
        | .ok (v,root,borrowed,borrowedLocals) =>
          let copies := match root with | none => copies | some root => copies ++ [(param.name,root)]
          return beginArguments {m with context := {c with reservations := borrowed}, localLoans := borrowedLocals}
            fn params args (bindings ++ [(param.name,v)]) copies reservations loans
      | .whileBody .. | .rangeBody .. | .callReturn .. =>
        return m.next (.failed (.invalid "value at statement continuation"))
  | .flow flow =>
    match m.stack with
    | [] => return m
    | k :: ks =>
      let m := {m with stack := ks}
      match k with
      | .whileBody e inv rank body rest previous =>
        match flow with
        | .normal | .continueLoop | .breakLoop =>
          return beginInvariants m e inv inv rank body rest previous flow
        | .returned _ => return m.next (.flow flow)
      | .rangeBody n kind cursor limit old body rest =>
        match flow with
        | .normal | .continueLoop => return beginRange m n kind (cursor+1) limit old body rest
        | .breakLoop => return {m with control := .statements rest, context := restoreLocal c n old}
        | .returned _ => return {m with control := .flow flow, context := restoreLocal c n old}
      | .callReturn caller copies loans readonly =>
        match copyOut caller c copies with
        | .error e => return m.next (.failed e)
        | .ok c =>
          let result := match flow with
            | .normal => Control.value .unit | .returned v => .value v
            | _ => .failed (.invalid "escaped loop exit")
          return {m with control := result, context := c, localLoans := loans, readonly := readonly}
      | _ => return m.next (.failed (.invalid "flow at expression continuation"))
  | .failed _error =>
    match m.stack with
    | [] => return m
    | k :: ks =>
      let m := {m with stack := ks}
      match k with
      | .callReturn caller copies loans readonly =>
        match copyOut caller c copies with
        | .ok c => return {m with context := c, localLoans := loans, readonly := readonly}
        | .error e => return m.next (.failed e)
      | .argument _ _ _ _ _ _ _ reservations loans => return {m with context := {c with reservations := reservations}, localLoans := loans}
      | .rangeBody n _ _ _ old _ _ => return {m with context := restoreLocal c n old}
      | _ => return m

/-- Kernel-checkable finite source paths, independent of search fuel. -/
inductive MachineSteps (layouts : List Layout) (p : Program) : Machine → Machine → Prop where
  | refl : MachineSteps layouts p m m
  | next (step : machineStep layouts p m = n) (rest : MachineSteps layouts p n t) :
      MachineSteps layouts p m t

def machineTerminal (m : Machine) : Bool :=
  m.stack.isEmpty && match m.control with | .flow _ | .value _ | .failed _ => true | _ => false

def runMachine (layouts : List Layout) (p : Program) : Nat → Machine → EvalM Machine
  | 0,_ => .error .exhausted
  | fuel+1,m => if machineTerminal m then .ok m else runMachine layouts p fuel (machineStep layouts p m)

theorem runMachine_sound (run : runMachine layouts p fuel m = .ok t) : MachineSteps layouts p m t := by
  induction fuel generalizing m with
  | zero => cases run
  | succ fuel ih =>
    simp only [runMachine] at run
    split at run
    · cases run; exact .refl
    · exact .next rfl (ih run)

def MachineExec (layouts : List Layout) (p : Program) (ss : List Stmt)
    (c : Context) (flow : Flow) (t : Context) : Prop :=
  ∃ loans readonly, MachineSteps layouts p {control := .statements ss, context := c}
    {control := .flow flow, context := t, localLoans := loans, readonly := readonly}

def MachineTraps (layouts : List Layout) (p : Program) (ss : List Stmt)
    (c : Context) (code : String) (t : Context) : Prop :=
  ∃ loans readonly, MachineSteps layouts p {control := .statements ss, context := c}
    {control := .failed (.trap code), context := t, localLoans := loans, readonly := readonly}

/-- Stop witness search at the outer call's body entry, after all arguments and
reservations. Nested argument calls have additional continuation frames. -/
def atCallEntry (m : Machine) : Bool :=
  match m.control,m.stack with
  | .statements _,[.callReturn _ _ _ _] => true
  | _,_ => false

def runUntil (layouts : List Layout) (p : Program) (stop : Machine → Bool) :
    Nat → Machine → EvalM Machine
  | 0,_ => .error .exhausted
  | fuel+1,m => if stop m then .ok m else runUntil layouts p stop fuel (machineStep layouts p m)

theorem runUntil_sound (run : runUntil layouts p stop fuel m = .ok t) :
    MachineSteps layouts p m t := by
  induction fuel generalizing m with
  | zero => cases run
  | succ fuel ih =>
    simp only [runUntil] at run
    split at run
    · cases run; exact .refl
    · exact .next rfl (ih run)

def callBodyEntry (fn : Function) (caller : Context) (bindings : List (String × Val))
    (copies : List (String × String)) : Machine := {
  control := .statements fn.body,context := callEntry caller bindings,
  stack := [.callReturn caller copies [] []],
  readonly := (fn.params.filter (fun p => !p.inout_)).map (·.name) }

def CallReady (layouts : List Layout) (p : Program) (fn : Function) (args : List Expr)
    (c caller : Context) (bindings : List (String × Val)) (copies : List (String × String)) : Prop :=
  p.find? (·.name == fn.name) = some fn ∧
  MachineSteps layouts p {control := .expression (.call fn.name args),context := c}
    (callBodyEntry fn caller bindings copies)

theorem prepare_call_sound (lookup : p.find? (·.name == fn.name) = some fn)
    (run : runUntil layouts p atCallEntry fuel
      {control := .expression (.call fn.name args),context := c} =
      .ok (callBodyEntry fn caller bindings copies)) :
    CallReady layouts p fn args c caller bindings copies := ⟨lookup,runUntil_sound run⟩

end S6.Surface
