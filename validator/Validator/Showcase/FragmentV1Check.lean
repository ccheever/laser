import Validator.Showcase.FragmentV1Exec

/-!
[inferred] Static shape/mode/alias checks complement the total interpreter.
Source-range correctness and invariant preservation remain S3 obligations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — checked IR remains the specification boundary.
-/
namespace Validator.Showcase.FragmentV1

def Ty.sameShape (a b : Ty) : Bool :=
  match a, b with
  | .bool, .bool | .lane128, .lane128 => true
  | .int w _ _, .int w' _ _ => w == w'
  | _, _ => false

def requireShape (a b : Ty) : EvalM Unit :=
  if a.sameShape b then pure () else throw "static type mismatch"

def intType : Ty → EvalM (Width × Signedness)
  | .int w sign _ => pure (w, sign)
  | _ => throw "expected integer type"

mutual
 def infer (f : Frame) : Expr → EvalM Ty
  | .local n => do pure (← f.binding n).decl.ty
  | .lit (.bool _) => pure .bool
  | .lit (.bits w _) => pure (.int w .unsigned)
  | .lit (.lane128 _) => pure .lane128
  | .len n => do discard (f.buffer n); pure (.int .w64 .unsigned .size)
  | .unary op sign e => do
    let (w, _) ← intType (← infer f e)
    pure (if op == .ctz || op == .clz then .int .w32 .unsigned else .int w sign)
  | .binary op sign a b => do
    let ta ← infer f a
    let tb ← infer f b
    if (op == .eq || op == .ne) && ta == .bool then
      requireShape .bool tb
      pure .bool
    else
      let (w, _) ← intType ta
      let (w', _) ← intType tb
      if op != .shl && op != .shr && w != w' then throw "static integer width mismatch"
      pure (if op == .eq || op == .ne || op == .lt || op == .le || op == .gt || op == .ge
        then .bool else .int w sign)
  | .andThen a b | .orElse a b => do
    requireShape .bool (← infer f a)
    requireShape .bool (← infer f b)
    pure .bool
  | .boolNot e => do requireShape .bool (← infer f e); pure .bool
  | .cast w sign e => do discard (intType (← infer f e)); pure (.int w sign)
  | .inRange _ e _ _ => do discard (intType (← infer f e)); pure .bool
  | .safe op _ a b _ _ => do
    let (w, _) ← intType (← infer f a)
    let (w', _) ← intType (← infer f b)
    if op != .shl && op != .shr && w != w' then throw "static safe width mismatch"
    if ![BinOp.add, .sub, .mul, .div, .rem, .shl, .shr].contains op then throw "static safe operator"
    pure .bool
  | .lane op es => do
    let ts ← inferList f es
    let expected : List Ty := match op with
      | .splat => [.int .w8 .unsigned]
      | .fromHalves => [.int .w64 .unsigned, .int .w64 .unsigned]
      | .not | .extract _ | .shr _ | .shrn4 | .low64 | .high64 => [.lane128]
      | _ => [.lane128, .lane128]
    if ts.length != expected.length then throw "static lane arity"
    discard ((expected.zip ts).mapM fun (a, b) => requireShape a b)
    pure (match op with | .shrn4 | .low64 | .high64 => .int .w64 .unsigned | .extract _ => .int .w8 .unsigned | _ => .lane128)
 def inferList (f : Frame) : List Expr → EvalM (List Ty)
  | [] => pure []
  | e :: es => do pure ((← infer f e) :: (← inferList f es))
end

def rankValue (f : Frame) (s : State) (e : Expr) : EvalM Int := do
  let (_, sign) ← intType (← infer f e)
  (← eval f s e).asInt sign

/-- Descriptors for shape checks; no fabricated bytes are executed. -/
def staticFrame (p : Program) (fn : Function) : EvalM Frame := do
  let (f, _) ← allocateFrame fn { mem := fun _ => 0, initialized := fun _ => false }
  let buffers := fn.params.filterMap fun param => match param with
    | .buffer b => some (Buffer.mk b.name b.name .tokens 0 0 b.layout b.writable)
    | _ => none
  let pools := p.constants.map fun c => Buffer.mk c.name c.name .constant 0 c.bytes.length "u8" false
  pure { f with buffers := buffers ++ pools }

def staticArg (caller : Frame) (acc : Prepared) (param : Param) (arg : CallArg) : EvalM Prepared := do
  match param, arg with
  | .value dst, .value e =>
    requireShape (← acc.callee.binding dst).decl.ty (← infer caller e)
    if overlap (← reads caller e) acc.reserved then throw "read of reserved inout root"
    if acc.supplied.contains dst then throw "repeated parameter"
    pure { acc with supplied := dst :: acc.supplied }
  | _, _ => prepareArg caller acc param arg

def staticArgs (caller : Frame) : Prepared → List Param → List CallArg → EvalM Prepared
  | acc, [], [] => pure acc
  | acc, p :: ps, a :: args => do staticArgs caller (← staticArg caller acc p a) ps args
  | _, _, _ => throw "static call arity"

def fieldType (p : Program) (f : Frame) (buf field : Name) : EvalM Ty := do
  let b ← f.buffer buf
  let l ← p.layout b.layout
  let field ← (l.fields.find? (·.name == field)).toExcept "static unknown field"
  pure field.ty

/-- Checks every branch, even dead ones. The producer cannot conceal a bad call. -/
def checkStmt (p : Program) (f : Frame) (depth : Nat) : Stmt → EvalM Unit
  | .skip => pure ()
  | .assign n e => do requireShape (← f.binding n).decl.ty (← infer f e)
  | .seq a b => do checkStmt p f depth a; checkStmt p f depth b
  | .guard e _ _ => do requireShape .bool (← infer f e)
  | .fact fact => do requireShape .bool (← infer f fact.proposition)
  | .checkAccess buf idx fields write _ => do
    discard (intType (← infer f idx))
    let b ← f.buffer buf
    if write && !b.writable then throw "static read-only access"
    if fields.isEmpty then throw "empty access proposition"
    for fld in fields do discard (fieldType p f buf fld)
  | .loadLane dst buf idx _ => do
    discard (intType (← infer f idx))
    discard (f.buffer buf)
    requireShape (← f.binding dst).decl.ty .lane128
  | .storeLane buf idx e _ => do
    discard (intType (← infer f idx))
    if !(← f.buffer buf).writable then throw "static read-only lane store"
    requireShape .lane128 (← infer f e)
  | .load dst buf idx field _ => do
    discard (intType (← infer f idx))
    requireShape (← f.binding dst).decl.ty (← fieldType p f buf field)
  | .store buf idx field e _ => do
    discard (intType (← infer f idx))
    if !(← f.buffer buf).writable then throw "static read-only store"
    requireShape (← fieldType p f buf field) (← infer f e)
  | .ite prep cond yes no => do
    checkStmt p f depth prep
    requireShape .bool (← infer f cond)
    checkStmt p f depth yes
    checkStmt p f depth no
  | .invariant clause => do requireShape .bool (← infer f clause.proposition)
  | .while prep cond ann body => do
    checkStmt p f depth prep
    requireShape .bool (← infer f cond)
    discard (intType (← infer f ann.rank))
    if ann.invariants.isEmpty then throw "loop requires invariant"
    for clause in ann.invariants ++ ann.iterationInvariants ++ ann.rankChecks do
      requireShape .bool (← infer f clause.proposition)
    for clause in ann.extraRanks do discard (intType (← infer f clause.proposition))
    checkStmt p f (depth + 1) body
  | .call dst name args _ => do
    let fn ← p.function name
    if !distinct dst || dst.length != fn.results.length then throw "static call result arity"
    let targets ← dst.mapM f.binding
    for (b, ty) in targets.zip fn.results do requireShape b.decl.ty ty
    let callee ← staticFrame p fn
    -- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — accumulate actual borrows once; pools remain reserved.
    let callee := { callee with buffers := callee.buffers.filter (·.role == .constant) }
    discard (staticArgs f { callee, state := { mem := fun _ => 0, initialized := fun _ => false } } fn.params args)
  | .ret es => do
    let ts ← inferList f es
    if ts.length != f.results.length then throw "static return arity"
    for (a, b) in f.results.zip ts do requireShape a b
  | .breakLoop | .continueLoop => if depth = 0 then throw "static loop exit outside loop" else pure ()

/-- The complete call closure, including condition preparation and dead branches. -/
def calls : Stmt → List Name
  | .seq a b => calls a ++ calls b
  | .ite prep _ a b => calls prep ++ calls a ++ calls b
  | .while prep _ _ body => calls prep ++ calls body
  | .call _ name _ _ => [name]
  | _ => []

def checkDAG (p : Program) : Nat → List Name → Name → EvalM Unit
  | 0, _, _ => throw "call graph depth/cycle"
  | fuel + 1, path, name => do
    if path.contains name then throw "static recursive call graph"
    let fn ← p.function name
    for callee in calls fn.body do checkDAG p fuel (name :: path) callee

def Program.validate (p : Program) : EvalM Unit := do
  if !distinct (p.functions.map (·.name)) || !distinct (p.layouts.map (·.name)) ||
      !distinct (p.constants.map (·.name)) then throw "duplicate program declaration"
  for l in p.layouts do if !l.valid then throw "invalid layout"
  for pool in p.constants do
    if pool.alignment = 0 then throw "invalid constant alignment"
    discard (p.layout "u8")
  discard (p.function p.entry.function)
  for fn in p.functions do
    let f ← staticFrame p fn
    if !distinct (f.buffers.map (·.name)) then throw "duplicate buffer/pool binding"
    if (f.bindings.map (·.decl.name)).any (fun n => f.buffers.any (·.name == n)) then
      throw "scalar/buffer name collision"
    let names := fn.params.flatMap fun param => match param with
      | .value n => [n] | .inout ns => ns | .buffer _ => []
    if !distinct names then throw "duplicate parameter"
    for param in fn.params do
      match param with
      | .value n => discard (f.binding n)
      | .inout ns => discard (rootBindings f ns)
      | .buffer b => discard (p.layout b.layout)
    checkStmt p f 0 fn.body
    checkDAG p (p.functions.length + 1) [] fn.name

/-- The producer should use this entry; raw start remains useful for malformed tests. -/
def startChecked (p : Program) (inputs : List (Name × Value)) (buffers : List Buffer)
    (mem : Mem) (initialized : Addr → Bool) : EvalM Config := do
  p.validate
  start p p.entry.function inputs buffers mem initialized

end Validator.Showcase.FragmentV1
