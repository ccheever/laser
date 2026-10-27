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
  | unit
  | optionSize (value : Option (BitVec 64))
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

def IntTy.signed : IntTy → Bool
  | .i53 | .i64 => true | _ => false

class Unsigned (k : IntTy) : Prop where
  nonsigned : k.signed = false

instance : Unsigned .u8 := ⟨rfl⟩
instance : Unsigned .u32 := ⟨rfl⟩
instance : Unsigned .size := ⟨rfl⟩

def IntTy.min : IntTy → Int
  | .i53 => -9007199254740991 | .i64 => -9223372036854775808 | _ => 0

def Val.asInt : Val → EvalM Int
  | .scalar k v => lift (v.asInt (if k.signed then .signed else .unsigned))
  | _ => .error (.invalid "expected integer")

def checkedInt (k : IntTy) (n : Int) : EvalM Val :=
  if k.min ≤ n ∧ n ≤ k.max then
    .ok (.scalar k (.bits k.width (BitVec.ofInt k.width.bits n)))
  else .error (.trap "E_OVERFLOW")


structure Context where
  locals : List (String × Val)
  buffers : List Buffer
  heap : State
  reservations : List (String × Bool) := []

abbrev Program := List Function

def Context.read (c : Context) (n : String) : EvalM Val := do
  let v ← match c.locals.find? (·.1 == n) with
  | some (_,v) => pure v
  | none => pure (.buffer (← lift ((c.buffers.find? (·.name == n)).toExcept ("unknown source local: " ++ n))))

  match v with
  | .buffer b =>
    if c.reservations.any (fun (region, exclusive) => region == b.region && exclusive) then
      throw (.trap "E_ACCESS_CONFLICT")
    else pure v
  | _ => pure v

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

/-- Signed arithmetic uses mathematical integers before representation truncation.
Pilot: numbers.rs:23–65; sema/types.rs:70–83. -/
def signedBinary (op : Op) (k : IntTy) (x y : Int) : EvalM Val :=
  match op with
  | .eq => .ok (.bool (x == y)) | .ne => .ok (.bool (x != y))
  | .lt => .ok (.bool (x < y)) | .le => .ok (.bool (x ≤ y))
  | .gt => .ok (.bool (x > y)) | .ge => .ok (.bool (x ≥ y))
  | .add => checkedInt k (x+y) | .sub => checkedInt k (x-y)
  | .mul => checkedInt k (x*y)
  | .shl | .shr =>
    if 0 ≤ y ∧ y < k.shiftBits then
      checkedInt k (if op == .shl then x * (2^y.toNat : Int) else x / (2^y.toNat : Int))
    else .error (.trap "E_OVERFLOW")
  | .bitOr => checkedInt k (((BitVec.ofInt 64 x ||| BitVec.ofInt 64 y).toInt))
  | _ => .error (.invalid "short circuit is not eager")

def unaryValue (op : Unary) (v : Val) : EvalM Val := do
  match op,v with
  | .not,.bool b => pure (.bool (!b))
  | .neg,.scalar k _ => checkedInt k (-(← v.asInt))
  | .not,.scalar k _ =>
    let n ← v.asInt
    checkedInt k (if k.signed then -n-1 else (k.max : Int)-n)
  | _,_ => throw (.invalid "unary operand")

def unwrapValue : Val → EvalM Val
  | .option32 (some v) => .ok (.scalar .u32 (.bits .w32 v))
  | .optionSize (some v) => .ok (.scalar .size (.bits .w64 v))
  | .option32 none | .optionSize none => .error (.trap "E_UNWRAP_NONE")
  | _ => .error (.invalid "unwrap requires Option")

def isNoneValue : Val → EvalM Val
  | .option32 v => .ok (.bool v.isNone)
  | .optionSize v => .ok (.bool v.isNone)
  | _ => .error (.invalid "is_none requires Option")

/-- Source bounds precede bit-vector arithmetic. They are not inferred from IR. -/
def checkedBinary (op : Op) (a b : Val) : EvalM Val := do
  match a, b with
  | .bool x, .bool y =>
    if op == .eq then pure (.bool (x == y))
    else if op == .ne then pure (.bool (x != y)) else throw (.invalid "bool operator")
  | .scalar k x, .scalar k' y =>
    if k.signed then
      if k != k' && op != .shl && op != .shr then throw (.invalid "source integer kind mismatch")
      return ← signedBinary op k (← Val.asInt (.scalar k x)) (← Val.asInt (.scalar k' y))
    let xn ← lift x.asNat
    let yn ← lift y.asNat
    if k != k' && op != .shl && op != .shr then throw (.invalid "source integer kind mismatch")
    match op with
    | .eq => pure (.bool (xn == yn))
    | .ne => pure (.bool (xn != yn))
    | .lt => pure (.bool (xn < yn))
    | .le => pure (.bool (xn ≤ yn))
    | .ge => pure (.bool (xn ≥ yn))
    | .gt => pure (.bool (xn > yn))
    | .mul =>
      if xn * yn ≤ k.max then pure (Val.nat k (xn * yn)) else throw (.trap "E_OVERFLOW")
    | .shr =>
      if yn < k.shiftBits then pure (Val.nat k (xn / 2^yn)) else throw (.trap "E_OVERFLOW")
    | .add =>
      if xn + yn ≤ k.max then pure (Val.nat k (xn + yn)) else throw (.trap "E_OVERFLOW")
    | .sub =>
      if yn ≤ xn then pure (Val.nat k (xn - yn)) else throw (.trap "E_OVERFLOW")
    | .shl =>
      if yn < k.shiftBits && xn * 2^yn ≤ k.max then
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
  -- Pilot heap.rs:293–297 distinguishes permission failure from bounds.
  if write && (!descriptor.writable || descriptor.role == .source || descriptor.role == .constant) then
    throw (.trap "E_ACCESS_CONFLICT")
  if ok then pure (b,fld,addr) else throw (.trap "E_INDEX_OUT_OF_RANGE")

def readElement (layouts : List Layout) (c : Context) (b : String) (i : Nat) : EvalM Val := do
  let (_, fld, addr) ← address layouts c b i "value" false
  pure (.scalar .u8 (fld.ty.read c.heap.mem addr))

/-- Preserve the source integer kind when a shared field is read. -/
def fieldValue (ty : Ty) (v : Value) : EvalM Val := do
  match ty with
  | .bool => match v with
    | .bool b => pure (.bool b)
    | _ => throw (.invalid "bool layout read")
  | .int .w8 .unsigned _ => pure (.scalar .u8 v)
  | .int .w32 .unsigned _ => pure (.scalar .u32 v)
  | .int .w64 .unsigned .size => pure (.scalar .size v)
  | .int .w64 .signed .i53 => pure (.scalar .i53 v)
  | .int .w64 .signed .machine => pure (.scalar .i64 v)
  | _ => throw (.invalid "unsupported source field layout")

def readField (layouts : List Layout) (c : Context) (b : String) (i : Nat) (f : String) : EvalM Val := do
  let (_,fld,addr) ← address layouts c b i f false
  fieldValue fld.ty (fld.ty.read c.heap.mem addr)

def readRecord (layouts : List Layout) (c : Context) (b : String) (i : Nat) : EvalM Val := do
  let descriptor ← c.buffer b
  let layout ← lift ((memoryProgram layouts).layout descriptor.layout)
  let fields ← layout.fields.mapM fun fld => do
    pure (fld.name, ← readField layouts c b i fld.name)
  pure (.record fields)

/-- Pure-expression certificates retained for existing proofs. General calls
and loops use SurfaceMachine; this fuel only bounds expression nesting. -/
def eval (layouts : List Layout) (p : Program) : Nat → Context → Expr → EvalM Val
  | 0, _, _ => .error .exhausted
  | fuel+1, c, e => do
    match e with
    | .boolean b => pure (.bool b)
    | .unary .neg (.num k n) => checkedInt k (-(n : Int))
    | .unary op e => unaryValue op (← eval layouts p fuel c e)
    | .cast e k => checkedInt k (← (← eval layouts p fuel c e).asInt)
    | .isNone e => isNoneValue (← eval layouts p fuel c e)
    | .record _ fs =>
      pure (.record (← fs.mapM fun (n,e,pun) => do pure (n, ← eval layouts p fuel c (if pun then .var n else e))))
    | .recordIndex b i => readRecord layouts c b (← lift (← eval layouts p fuel c i).asNat)
    | .select e f => getField (← eval layouts p fuel c e) f
    | .matchNat e arms =>
      let n ← lift (← eval layouts p fuel c e).asNat
      let arm ← match arms.find? (fun a => a.1.isNone || a.1 == some n) with
        | some (_,arm) => pure arm
        | none => throw (.trap "E_NONEXHAUSTIVE_MATCH")
      eval layouts p fuel c arm
    | .newline e => eval layouts p fuel c e
    | .var n => c.read n
    | .num k n =>
      if n ≤ k.max then pure (Val.nat k n) else throw (.trap "E_OVERFLOW")
    | .field r f => getField (← c.read r) f
    | .len b =>
      let b ← c.buffer b
      if b.length ≤ IntTy.size.max then pure (Val.nat .size b.length)
      else throw (.trap "E_OVERFLOW")
    | .index b i => readElement layouts c b (← lift (← eval layouts p fuel c i).asNat)
    | .element b i f =>
      let (_, fld, addr) ← address layouts c b (← lift (← eval layouts p fuel c i).asNat) f false
      let kind ← match fld.ty with
        | .int .w8 .unsigned _ => pure IntTy.u8
        | .int .w32 .unsigned _ => pure IntTy.u32
        | .int .w64 .unsigned .size => pure IntTy.size
        | _ => throw (.invalid "unsupported source field type")
      pure (.scalar kind (fld.ty.read c.heap.mem addr))
    | .someSize e =>
      match ← eval layouts p fuel c e with
      | .scalar .size (.bits .w64 v) => pure (.optionSize (some v))
      | _ => throw (.invalid "Some requires size")
    | .noneSize => pure (.optionSize none)
    | .conditional test yes no =>
      if ← lift (← eval layouts p fuel c test).asBool then eval layouts p fuel c yes
      else eval layouts p fuel c no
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
      | .option32 none | .optionSize none => throw (.trap "E_UNWRAP_NONE")
      | .optionSize (some b) => pure (.scalar .size (.bits .w64 b))
      | _ => throw (.invalid "unwrap requires Option")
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
  | .memory _ fld addr => fieldValue fld.ty (fld.ty.read c.heap.mem addr)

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
    | .bool b =>
      if !fld.ty.accepts (.bool b) then throw (.invalid "source store type")
      let heap := { c.heap with mem := (Value.bool b).write c.heap.mem addr }
      pure { c with heap := heap.markInitialized addr fld.ty.bytes }
    | _ => throw (.invalid "source scalar store required")

/-- Legacy buffer-only argument certificates. General scalar/record inout uses
SurfaceMachine.prepareArgument and copyOut. A read borrow conflicts with an
earlier exclusive buffer borrow in written argument order. -/
def capture (layouts : List Layout) (p : Program) (fuel : Nat) :
    Context → List Param → List Expr → EvalM (List (String × Val))
  | _, [], [] => pure []
  | c, param :: params, arg :: args => do
    let value ← eval layouts p fuel c arg
    let (value, reservations) ← match value with
      | .buffer b => do
        if param.inout_ then
          match arg with
          | .var _ => pure ()
          | _ => throw (.invalid "inout requires a named buffer root")
        if param.inout_ && (!b.writable || c.reservations.any (fun r => r.1 == b.region)) then
          throw (.trap "E_ACCESS_CONFLICT")
        pure (.buffer {b with writable := param.inout_ && b.writable},
          (b.region,param.inout_) :: c.reservations)
      | _ =>
        if param.inout_ then throw (.invalid "scalar inout outside bounded surface subset")
        else pure (value,c.reservations)
    let rest ← capture layouts p fuel {c with reservations := reservations} params args
    pure ((param.name,value) :: rest)
  | _, _, _ => throw (.invalid "call arity")

def callEntry (caller : Context) (bindings : List (String × Val)) : Context :=
  {locals := bindings, buffers := [], heap := caller.heap, reservations := caller.reservations}

def callExit (caller callee : Context) : Context := {caller with heap := callee.heap}

end S6.Surface
