import S6.SurfaceProgram

/-!
[inferred] A deliberately small source-kind reconstruction checker, independent
of the kinds attached to numeric terms. It checks those annotations only after
inferring Laser's kind from syntax and its expected-type context.
[observed] Laser: crates/laser-sema/src/check/expr.rs:207–322,724–751,981–990;
check/blocks.rs (typed bindings, assignments and return context), check/calls.rs
(parameter expectations), src/patterns.rs (match arm result expectations).
-- @ref LLP 0002.003#4-sequence-gates-and-cost — bind invisible literal kinds as well as printed tokens.
-/
namespace S6.Surface.Typing
open S6.Pilot

inductive InferredTy where
  | int (kind : IntTy) | bool | unit | record (name : String)
  | buffer (element : String) | option (kind : IntTy)
  deriving BEq, Repr, DecidableEq

abbrev Env := List (String × InferredTy)
abbrev Check := Except String

def fromSTy : STy → InferredTy
  | .int k => .int k | .bool => .bool | .bytes => .buffer "u8"
  | .tokens => .buffer "Token" | .state => .record "State"
  | .optionSize => .option .size | .named n => .record n | .list n => .buffer n

def lookup (env : Env) (name : String) : Check InferredTy :=
  ((env.find? (·.1 == name)).map Prod.snd).toExcept ("unknown binding " ++ name)

def integer : InferredTy → Check IntTy
  | .int k => .ok k | t => .error ("expected integer, got " ++ reprStr t)

def field (decls : List RecordDecl) (ty : InferredTy) (name : String) : Check InferredTy := do
  let .record recordName := ty | throw "field on non-record"
  let decl ← (decls.find? (·.name == recordName)).toExcept ("unknown record " ++ recordName)
  let (_,ty) ← (decl.fields.find? (·.1 == name)).toExcept ("unknown field " ++ name)
  pure (fromSTy ty)

def element : InferredTy → Check InferredTy
  | .buffer "u8" => .ok (.int .u8)
  | .buffer name => .ok (.record name)
  | _ => .error "index on non-buffer"

def expect (actual : InferredTy) (wanted : Option InferredTy) : Check InferredTy := do
  if wanted.any (· != actual) then throw ("type mismatch: " ++ reprStr actual ++ " / " ++ reprStr wanted)
  pure actual

def literalNumber : Expr → Bool
  | .num .. => true | .unary .neg e => literalNumber e
  | .group e | .newline e => literalNumber e
  | _ => false

def numericHint : Option InferredTy → Bool
  | some (.int _) => true | _ => false

mutual
 def infer (decls : List RecordDecl) (program : Program) (env : Env)
     (want : Option InferredTy) (expr : Expr) : Check InferredTy := do
  let actual ← match expr with
  | .num carried n => do
    let inferred := match want with | some (.int k) => k | _ => IntTy.i53
    if carried != inferred then throw ("literal kind: carried " ++ carried.text ++ ", inferred " ++ inferred.text)
    if n > inferred.max then throw "literal out of range"
    pure (.int inferred)
  | .boolean _ => pure .bool
  | .var n => lookup env n
  | .group e | .newline e => infer decls program env want e
  | .unary .neg (.num carried n) => do
    let inferred := match want with | some (.int k) => k | _ => IntTy.i53
    if carried != inferred || !inferred.signed || (n : Int) > -inferred.min then
      throw "negative literal kind/range"
    pure (.int inferred)
  | .unary op e => do
    let ty ← infer decls program env want e
    match op,ty with
    | .not,.bool => pure .bool
    | _,.int k => if op == .neg && !k.signed then throw "unsigned negation" else pure ty
    | _,_ => throw "unary operand"
  | .cast e k => do
    discard (integer (← infer decls program env none e))
    pure (.int k)
  | .field r f => field decls (← lookup env r) f
  | .len b => do
    let .buffer _ ← lookup env b | throw "len on non-buffer"
    pure (.int .size)
  | .index b i => do
    discard (infer decls program env (some (.int .size)) i)
    let .buffer "u8" ← lookup env b | throw "byte index constructor on non-bytes"
    pure (.int .u8)
  | .recordIndex b i => do
    discard (infer decls program env (some (.int .size)) i)
    let .buffer name ← lookup env b | throw "record index on non-buffer"
    if name == "u8" then throw "record index constructor on bytes"
    pure (.record name)
  | .element b i f => do
    discard (infer decls program env (some (.int .size)) i)
    field decls (← element (← lookup env b)) f
  | .select e f => field decls (← infer decls program env none e) f
  | .someSize e => do
    discard (infer decls program env (some (.int .size)) e)
    pure (.option .size)
  | .noneSize => pure (.option .size)
  | .tryU32 e => do
    discard (integer (← infer decls program env none e))
    pure (.option .u32)
  | .unwrap e => do
    let .option k ← infer decls program env none e | throw "unwrap on non-option"
    pure (.int k)
  | .isNone e => do
    let .option _ ← infer decls program env none e | throw "is_none on non-option"
    pure .bool
  | .binary op lhs rhs => do
    if op == .andThen || op == .orElse then
      discard (infer decls program env (some .bool) lhs)
      discard (infer decls program env (some .bool) rhs)
      pure .bool
    else
      let compare := [Op.eq,.ne,.lt,.le,.gt,.ge].contains op
      let hint := if compare then none else want
      let (a,b) ← if op == .shl || op == .shr then do
          let a ← infer decls program env hint lhs
          let b ← infer decls program env none rhs
          discard (integer b)
          pure (a,b)
        else inferPair decls program env hint lhs rhs
      if op != .shl && op != .shr && a != b then throw "operand kind mismatch"
      if compare then
        match a with
        | .int _ => pure .bool
        | .bool => if op == .eq || op == .ne then pure .bool else throw "ordered bool"
        | _ => throw "comparison operand"
      else
        discard (integer a)
        pure a
  | .conditional c yes no => do
    discard (infer decls program env (some .bool) c)
    let t ← infer decls program env want yes
    discard (expect (← infer decls program env want no) (some t))
    pure t
  | .matchNat e arms => do
    let k ← integer (← infer decls program env none e)
    if arms.isEmpty then throw "empty match"
    inferArms decls program env want k arms
  | .call n args => do
    let fn ← (program.find? (·.name == n)).toExcept ("unknown function " ++ n)
    inferArgs decls program env fn.params args
    pure (fn.result.map fromSTy |>.getD .unit)
  | .record n fs => do
    let decl ← (decls.find? (·.name == n)).toExcept ("unknown record " ++ n)
    if fs.length != decl.fields.length || (fs.map (·.1)).eraseDups.length != fs.length then
      throw "record fields missing/duplicated"
    inferFields decls program env n fs
    pure (.record n)
  expect actual want
 termination_by 2 * sizeOf expr + 1
 decreasing_by all_goals simp_all [Prod.mk.sizeOf_spec, List.cons.sizeOf_spec] <;> omega
 def inferPair (decls : List RecordDecl) (program : Program) (env : Env)
     (want : Option InferredTy) (lhs rhs : Expr) : Check (InferredTy × InferredTy) := do
  if literalNumber lhs && !literalNumber rhs && !numericHint want then
    let b ← infer decls program env none rhs
    let a ← infer decls program env (some b) lhs
    pure (a,b)
  else
    let a ← infer decls program env want lhs
    let b ← infer decls program env (some a) rhs
    pure (a,b)
 termination_by 2 * (sizeOf lhs + sizeOf rhs) + 2
 decreasing_by all_goals simp_all <;> omega
 def inferArgs (decls : List RecordDecl) (program : Program) (env : Env) :
     List Param → List Expr → Check Unit
  | [],[] => pure ()
  | param :: params,arg :: args => do
    discard (infer decls program env (some (fromSTy param.type)) arg)
    if param.inout_ && arg.root?.isNone then throw "inout needs root"
    inferArgs decls program env params args
  | _,_ => throw "argument arity"
 termination_by params args => 2 * sizeOf args
 decreasing_by all_goals simp_all <;> omega
 def inferFields (decls : List RecordDecl) (program : Program) (env : Env)
     (name : String) : List (String × Expr × Bool) → Check Unit
  | [] => pure ()
  | (n,e,pun) :: fs => do
    let ty ← field decls (.record name) n
    discard (infer decls program env (some ty) (if pun then .var n else e))
    inferFields decls program env name fs
 termination_by fs => 2 * sizeOf fs
 decreasing_by all_goals (try split) <;> simp_all <;> omega
 def inferArms (decls : List RecordDecl) (program : Program) (env : Env)
     (want : Option InferredTy) (kind : IntTy) : List (Option Nat × Expr) → Check InferredTy
  | [] => throw "empty match"
  | (n,e) :: rest => do
    if n.any (· > kind.max) then throw "pattern out of range"
    let ty ← infer decls program env want e
    if rest.isEmpty then pure ty else do
      let other ← inferArms decls program env want kind rest
      discard (expect other (some ty))
      pure ty
 termination_by arms => 2 * sizeOf arms
 decreasing_by all_goals simp_all <;> omega
end

def placeType (decls : List RecordDecl) (program : Program) (env : Env) : Place → Check InferredTy
  | .local n => lookup env n
  | .field r f => do field decls (← lookup env r) f
  | .element b i f => do
    discard (infer decls program env (some (.int .size)) i)
    field decls (← element (← lookup env b)) f

mutual
 def statements (decls : List RecordDecl) (program : Program) (result : InferredTy)
     (env : Env) : List Stmt → Check Env
  | [] => pure env
  | stmt :: rest => do
    let next ← statement decls program result env stmt
    statements decls program result next rest
 def statement (decls : List RecordDecl) (program : Program) (result : InferredTy)
     (env : Env) : Stmt → Check Env
  | .letMut n e => do
    let t ← infer decls program env none e
    pure ((n,t) :: env.filter (·.1 != n))
  | .binding _ n ty e => do
    let t ← infer decls program env (ty.map fromSTy) e
    pure ((n,t) :: env.filter (·.1 != n))
  | .set pl e | .addAssign pl e | .subAssign pl e => do
    let t ← placeType decls program env pl
    discard (infer decls program env (some t) e)
    pure env
  | .result e | .earlyReturn e => do
    discard (infer decls program env (some result) e)
    pure env
  | .assert_ e => do
    discard (infer decls program env (some .bool) e)
    pure env
  | .invoke n args => do
    discard (infer decls program env (some .unit) (.call n args))
    pure env
  | .branch e yes no => do
    discard (infer decls program env (some .bool) e)
    discard (statements decls program result env yes)
    discard (statements decls program result env no)
    pure env
  | .elseIf e yes next => do
    discard (infer decls program env (some .bool) e)
    discard (statements decls program result env yes)
    discard (statement decls program result env next)
    pure env
  | .loop e inv rank body => do
    discard (infer decls program env (some .bool) e)
    discard (infer decls program env (some .bool) inv)
    discard (integer (← infer decls program env none rank))
    discard (statements decls program result env body)
    pure env
  | .annotatedLoop e inv rank body => do
    discard (infer decls program env (some .bool) e)
    for clause in inv do discard (infer decls program env (some .bool) clause)
    discard (integer (← infer decls program env none rank))
    discard (statements decls program result env body)
    pure env
  | .forRange n lo hi body => do
    let (t,_) ← inferPair decls program env none lo hi
    discard (integer t)
    discard (statements decls program result ((n,t) :: env.filter (·.1 != n)) body)
    pure env
  | .breakLoop | .continueLoop => pure env
end

def function (decls : List RecordDecl) (program : Program) (fn : Function) : Check Unit := do
  discard (statements decls program (fn.result.map fromSTy |>.getD .unit)
    (fn.params.map (fun p => (p.name,fromSTy p.type))) fn.body)

def declaration (decls : List RecordDecl) (d : RecordDecl) : Bool :=
  (d.fields.map (·.1)).eraseDups.length == d.fields.length &&
  d.fields.all (fun (_,t) => match fromSTy t with
    | .int _ | .bool => true
    | .record n => decls.any (·.name == n)
    | _ => false)

set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option cbv.maxSteps 10000000

-- Twenty-three kernel-checked certificates, one per bound term.
theorem letter_typed : function declarations fullProgram letter = .ok () := by cbv
theorem digit_typed : function declarations fullProgram digit = .ok () := by cbv
theorem hexFn_typed : function declarations fullProgram hexFn = .ok () := by cbv
theorem spaceFn_typed : function declarations fullProgram spaceFn = .ok () := by cbv
theorem word_typed : function declarations fullProgram word = .ok () := by cbv
theorem atFn_typed : function declarations fullProgram atFn = .ok () := by cbv
theorem identEnd_typed : function declarations fullProgram identEnd = .ok () := by cbv
theorem frame_typed : function declarations fullProgram frame = .ok () := by cbv
theorem templateEnd_typed : function declarations fullProgram templateEnd = .ok () := by cbv
theorem declaration_typed : function declarations fullProgram S6.Pilot.declaration = .ok () := by cbv
theorem vendorEnd_typed : function declarations fullProgram vendorEnd = .ok () := by cbv
theorem trimmedEnd_typed : function declarations fullProgram trimmedEnd = .ok () := by cbv
theorem punct_typed : function declarations fullProgram punct = .ok () := by cbv
theorem emit_typed : function declarations fullProgram emit = .ok () := by cbv
theorem scanLine_typed : function declarations fullProgram scanLine = .ok () := by cbv
theorem lexSpans_typed : function declarations fullProgram lexSpans = .ok () := by cbv
theorem thresholdDigit_typed : function declarations fullProgram thresholdDigit = .ok () := by cbv
theorem numberOverflows_typed : function declarations fullProgram numberOverflows = .ok () := by cbv
theorem tokenDecl_typed : declaration declarations tokenDecl = true := by decide
theorem stateDecl_typed : declaration declarations stateDecl = true := by decide
theorem refusalDecl_typed : declaration declarations refusalDecl = true := by decide
theorem levelDecl_typed : declaration declarations levelDecl = true := by decide
theorem lexOutDecl_typed : declaration declarations lexOutDecl = true := by decide

-- A token-identical width mutation is rejected by kernel evaluation.
def wrongLiteral : Function := {letter with body := [.result
  (.binary .orElse
    (.binary .andThen (.binary .ge (.var "c") (.num .i64 65)) (.binary .le (.var "c") (.num .u8 90)))
    (.binary .andThen (.binary .ge (.var "c") (.num .u8 97)) (.binary .le (.var "c") (.num .u8 122))))]}
example : wrongLiteral.print = letter.print := by cbv
example : function declarations fullProgram wrongLiteral =
    .error "literal kind: carried i64, inferred u8" := by cbv
example : infer declarations fullProgram [] none (.num .i53 1) = .ok (.int .i53) := by cbv
example : infer declarations fullProgram [] none (.num .size 1) =
    .error "literal kind: carried size, inferred i53" := by cbv
end S6.Surface.Typing
