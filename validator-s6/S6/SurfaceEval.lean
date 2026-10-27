import S6.SurfaceSyntax

/-!
[inferred] Source expressions read borrowed descriptors and the common byte heap.
They never evaluate a skipped operand. Records are source bundles, not IR locals.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded S6 surface meaning.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1

inductive Val where
  | scalar (kind : IntTy) (value : Value)
  | bool (value : Bool)
  | option32 (value : Option (BitVec 32))
  | buffer (descriptor : Buffer)
  | record (fields : List (String × Val))
  deriving Repr

def Val.nat (k : IntTy) (n : Nat) : Val := .scalar k (.bits k.width (BitVec.ofNat k.width.bits n))
def Val.asNat : Val → Except String Nat
  | .scalar _ v => v.asNat | _ => .error "expected integer"
def Val.asBool : Val → Except String Bool
  | .bool b => .ok b | _ => .error "expected bool"

inductive Error where
  | trap (code : String)
  | invalid (message : String)
  | exhausted
  deriving Repr, DecidableEq

abbrev EvalM := Except Error

def lift (e : Except String α) : EvalM α := e.mapError .invalid

structure Context where
  locals : List (String × Val)
  buffers : List Buffer
  heap : State

abbrev Program := List Function

def Context.read (c : Context) (n : String) : EvalM Val := do
  match c.locals.find? (·.1 == n) with
  | some (_,v) => pure v
  | none => pure (.buffer (← lift ((c.buffers.find? (·.name == n)).toExcept ("unknown source local: " ++ n))))

def Context.buffer (c : Context) (n : String) : EvalM Buffer := do
  match ← c.read n with
  | .buffer b => pure b
  | _ => throw (.invalid "expected buffer descriptor")

def Context.set (c : Context) (n : String) (v : Val) : Context :=
  { c with locals := (n,v) :: c.locals.filter (·.1 != n) }

def getField (v : Val) (f : String) : EvalM Val := do
  match v with
  | .record fs => lift (((fs.find? (·.1 == f)).map Prod.snd).toExcept "unknown source field")
  | _ => throw (.invalid "expected source record")

/-- Source bounds precede bit-vector arithmetic. They are not inferred from IR. -/
def checkedBinary (op : Op) (a b : Val) : EvalM Val := do
  match a, b with
  | .bool x, .bool y =>
    if op == .eq then pure (.bool (x == y)) else throw (.invalid "bool operator")
  | .scalar k x, .scalar k' y =>
    let xn ← lift x.asNat
    let yn ← lift y.asNat
    if k != k' && op != .shl then throw (.invalid "source integer kind mismatch")
    match op with
    | .eq => pure (.bool (xn == yn))
    | .lt => pure (.bool (xn < yn))
    | .le => pure (.bool (xn ≤ yn))
    | .ge => pure (.bool (xn ≥ yn))
    | .add =>
      if xn + yn ≤ k.max then pure (Val.nat k (xn + yn)) else throw (.trap "E_OVERFLOW")
    | .sub =>
      if yn ≤ xn then pure (Val.nat k (xn - yn)) else throw (.trap "E_OVERFLOW")
    | .shl =>
      if yn < k.width.bits && xn * 2^yn ≤ k.max then
        pure (Val.nat k (xn * 2^yn)) else throw (.trap "E_OVERFLOW")
    | .bitOr =>
      let v ← lift (evalBinary .or .unsigned x y)
      let n ← lift v.asNat
      if n ≤ k.max then pure (.scalar k v) else throw (.trap "E_OVERFLOW")
    | _ => throw (.invalid "short circuit is not an eager operator")
  | _, _ => throw (.invalid "source operand mismatch")

/-- The shared memory calculator needs layouts, not source functions. -/
def memoryProgram (layouts : List Layout) : Validator.Showcase.FragmentV1.Program := {
  provenance := ⟨"fragment-v1","","","",[],[]⟩
  layouts := layouts
  constants := []
  functions := []
  entry := {
    function := ""
    source := ""
    logicalLength := ""
    tokens := ""
    tokenCapacity := ""
    refusals := ""
    levels := ""
    saved := ""
    frameArea := ""
    frameBytes := 0 } }

/-- Reuse descriptor/layout/address rules, with a literal index and no IR locals. -/
def address (layouts : List Layout) (c : Context) (buf : String) (i : Nat)
    (field : String) (write : Bool) : EvalM (Buffer × Field × Validator.Addr) := do
  let p := memoryProgram layouts
  let descriptor ← c.buffer buf
  let f : Frame := ⟨"", [], [{descriptor with name := buf}], []⟩
  let (b, fld, addr, ok) ← lift (accessAddress p f c.heap buf
    (.lit (.bits .w64 (BitVec.ofNat 64 i))) field write)
  if ok then pure (b,fld,addr) else throw (.trap "E_INDEX_OUT_OF_RANGE")

def readElement (layouts : List Layout) (c : Context) (b : String) (i : Nat) : EvalM Val := do
  let (_, fld, addr) ← address layouts c b i "value" false
  pure (.scalar .u8 (fld.ty.read c.heap.mem addr))

/-- Fuel bounds expression nesting and pure call depth. `Exec` below is an
inductive finite derivation, so it makes no bounded-loop assumption. -/
def eval (layouts : List Layout) (p : Program) : Nat → Context → Expr → EvalM Val
  | 0, _, _ => .error .exhausted
  | fuel+1, c, e => do
    match e with
    | .var n => c.read n
    | .num k n =>
      if n ≤ k.max then pure (Val.nat k n) else throw (.trap "E_OVERFLOW")
    | .field r f => getField (← c.read r) f
    | .len b =>
      let b ← c.buffer b
      if b.length ≤ IntTy.size.max then pure (Val.nat .size b.length)
      else throw (.trap "E_OVERFLOW")
    | .index b i => readElement layouts c b (← lift (← eval layouts p fuel c i).asNat)
    | .binary .andThen l r =>
      if ← lift (← eval layouts p fuel c l).asBool then
        pure (.bool (← lift (← eval layouts p fuel c r).asBool))
      else pure (.bool false)
    | .binary .orElse l r =>
      if ← lift (← eval layouts p fuel c l).asBool then pure (.bool true)
      else pure (.bool (← lift (← eval layouts p fuel c r).asBool))
    | .binary op l r => checkedBinary op (← eval layouts p fuel c l) (← eval layouts p fuel c r)
    | .tryU32 e =>
      let n ← lift (← eval layouts p fuel c e).asNat
      pure (.option32 (if n ≤ IntTy.u32.max then some (BitVec.ofNat 32 n) else none))
    | .unwrap e =>
      match ← eval layouts p fuel c e with
      | .option32 (some b) => pure (.scalar .u32 (.bits .w32 b))
      | .option32 none => throw (.trap "E_UNWRAP_NONE")
      | _ => throw (.invalid "unwrap requires Option<u32>")
    | .group e => eval layouts p fuel c e
    | .call n args =>
      let fn ← lift ((p.find? (·.name == n)).toExcept "unknown pure function")
      let vs ← args.mapM (eval layouts p fuel c)
      if vs.length != fn.params.length || fn.params.any (·.inout_) then
        throw (.invalid "pure call signature")
      let callee := { c with locals := (fn.params.map (·.name)).zip vs }
      match fn.body with
      | [.result e] => eval layouts p fuel callee e
      | [.branch test [.result yes] [.result no]] =>
        if ← lift (← eval layouts p fuel callee test).asBool then eval layouts p fuel callee yes
        else eval layouts p fuel callee no
      | _ => throw (.invalid "callee outside pure pilot subset")

/-- Check the place before evaluating the RHS. -/
inductive Target where
  | local (name : String)
  | field (record field : String)
  | memory (buffer : Buffer) (field : Field) (addr : Validator.Addr)

def place (layouts : List Layout) (p : Program) (fuel : Nat) (c : Context) : Place → EvalM Target
  | .local n => pure (.local n)
  | .field r f => do discard (getField (← c.read r) f); pure (.field r f)
  | .element b i f => do
    let n ← lift (← eval layouts p fuel c i).asNat
    let (buf,fld,addr) ← address layouts c b n f true
    pure (.memory buf fld addr)

def Target.read (c : Context) : Target → EvalM Val
  | .local n => c.read n
  | .field r f => do getField (← c.read r) f
  | .memory _ _ _ => throw (.invalid "memory compound assignment outside pilot")

def Target.write (c : Context) (v : Val) : Target → EvalM Context
  | .local n => pure (c.set n v)
  | .field r f => do
    match ← c.read r with
    | .record fs => pure (c.set r (.record ((f,v) :: fs.filter (·.1 != f))))
    | _ => throw (.invalid "expected source record")
  | .memory _ fld addr => do
    match v with
    | .scalar _ value =>
      if !fld.ty.accepts value then throw (.invalid "source store type")
      let heap := { c.heap with mem := value.write c.heap.mem addr }
      let heap := heap.markInitialized addr fld.ty.bytes
      pure { c with heap := heap }
    | _ => throw (.invalid "source scalar store required")

inductive Flow where
  | normal | returned (value : Val)
  deriving Repr

/-- Invariant/rank annotations are printed but erased for runtime meaning.
No correspondence is claimed for IR annotation failures. -/
inductive Exec (layouts : List Layout) (p : Program) : List Stmt → Context → Flow → Context → Prop where
  | nil : Exec layouts p [] c .normal c
  | letMut (value : eval layouts p fuel c e = .ok v)
      (rest : Exec layouts p ss (c.set n v) flow t) :
      Exec layouts p (.letMut n e :: ss) c flow t
  | set (target : place layouts p fuel c pl = .ok dst)
      (value : eval layouts p fuel c e = .ok v)
      (write : dst.write c v = .ok middle)
      (rest : Exec layouts p ss middle flow t) : Exec layouts p (.set pl e :: ss) c flow t
  | addAssign (target : place layouts p fuel c pl = .ok dst)
      (lhs : dst.read c = .ok x) (rhs : eval layouts p fuel c e = .ok y)
      (sum : checkedBinary .add x y = .ok v) (write : dst.write c v = .ok middle)
      (rest : Exec layouts p ss middle flow t) : Exec layouts p (.addAssign pl e :: ss) c flow t
  | branch (test : eval layouts p fuel c e = .ok (.bool b))
      (body : Exec layouts p ((if b then yes else no) ++ ss) c flow t) :
      Exec layouts p (.branch e yes no :: ss) c flow t
  | loopFalse (test : eval layouts p fuel c e = .ok (.bool false))
      (rest : Exec layouts p ss c flow t) : Exec layouts p (.loop e inv rank body :: ss) c flow t
  | loopTrue (test : eval layouts p fuel c e = .ok (.bool true))
      (bodyRun : Exec layouts p body c .normal middle)
      (rest : Exec layouts p (.loop e inv rank body :: ss) middle flow t) :
      Exec layouts p (.loop e inv rank body :: ss) c flow t
  | result (value : eval layouts p fuel c e = .ok v) :
      Exec layouts p [.result e] c (.returned v) c

end S6.Surface
