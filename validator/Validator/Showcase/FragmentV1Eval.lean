import Validator.Showcase.FragmentV1

/-!
[inferred] Pure operations and explicit local/cell environments for S2.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — machine widths and calls.
-/
namespace Validator.Showcase.FragmentV1

abbrev EvalM := Except String

def _root_.Option.toExcept (o : Option α) (message : String) : Except String α :=
  match o with | some a => .ok a | none => .error message

structure Binding where
  decl : Local
  cell : Nat
  root : Nat
  deriving Repr

structure Frame where
  function : Name
  bindings : List Binding
  buffers : List Buffer
  results : List Ty
  deriving Repr

structure State where
  cells : Nat → Option Value := fun _ => none
  nextCell : Nat := 0
  mem : Mem
  initialized : Addr → Bool
  /-- Reverse chronological, so recording is constant time. -/
  accesses : List Access := []

def State.setCell (s : State) (cell : Nat) (v : Value) : State :=
  { s with cells := fun i => if i = cell then some v else s.cells i }

def Frame.binding (f : Frame) (name : Name) : EvalM Binding :=
  (f.bindings.find? (·.decl.name == name)).toExcept ("unknown local: " ++ name)

def Frame.buffer (f : Frame) (name : Name) : EvalM Buffer :=
  (f.buffers.find? (·.name == name)).toExcept ("unknown buffer: " ++ name)

def Frame.read (f : Frame) (s : State) (name : Name) : EvalM Value := do
  let b ← f.binding name
  (s.cells b.cell).toExcept ("uninitialized local: " ++ name)

def Ty.valid : Ty → Bool
  | .int w sign .size => w == .w64 && sign == .unsigned
  | .int w sign .i53 => w == .w64 && sign == .signed
  | _ => true

def Ty.accepts (ty : Ty) (v : Value) : Bool :=
  match ty, v with
  | .bool, .bool _ => true
  | .int w _ _, .bits w' _ => w == w'
  | .lane128, .lane128 _ => true
  | _, _ => false

def Frame.write (f : Frame) (s : State) (name : Name) (v : Value) : EvalM State := do
  let b ← f.binding name
  if b.decl.ty.accepts v then pure (s.setCell b.cell v)
  else throw ("local type mismatch: " ++ name)

def Value.asBool : Value → EvalM Bool
  | .bool b => pure b
  | _ => throw "expected bool"

def Value.asNat : Value → EvalM Nat
  | .bits _ b => pure b.toNat
  | _ => throw "expected integer"

def integer (sign : Signedness) {w : Nat} (b : BitVec w) : Int :=
  if sign == .signed then b.toInt else b.toNat

def Value.asInt (sign : Signedness) : Value → EvalM Int
  | .bits _ b => pure (integer sign b)
  | _ => throw "expected integer"

def evalUnary (op : UnOp) (sign : Signedness) : Value → EvalM Value
  | .bits w a =>
    let extended : BitVec 64 := BitVec.ofInt 64 (integer sign a)
    match op with
    | .neg => pure (.bits w (-a))
    | .not => pure (.bits w (~~~a))
    | .ctz => pure (.bits .w32 (extended.ctz.setWidth 32))
    | .clz => pure (.bits .w32 (extended.clz.setWidth 32))
  | _ => throw "integer unary operand required"

/-- Shifts permit an independently typed integer count. All others require equal widths. -/
def evalBinary (op : BinOp) (sign : Signedness) (a b : Value) : EvalM Value := do
  match a, b with
  | .bool x, .bool y =>
    match op with
    | .eq => pure (.bool (x == y))
    | .ne => pure (.bool (x != y))
    | _ => throw "invalid bool operator"
  | .bits w x, .bits w' y =>
    if op == .shl || op == .shr then
      if y.toNat ≥ w.bits then throw "unchecked shift count"
      else if op == .shl then pure (.bits w (x <<< y.toNat))
      else if sign == .signed then pure (.bits w (x.sshiftRight y.toNat))
      else pure (.bits w (x >>> y.toNat))
    else if h : w = w' then
      let y : BitVec w.bits := h ▸ y
      let xi := integer sign x
      let yi := integer sign y
      match op with
      | .add => pure (.bits w (x + y))
      | .sub => pure (.bits w (x - y))
      | .mul => pure (.bits w (x * y))
      | .div => if y = 0 then throw "unchecked zero divisor"
                else pure (.bits w (BitVec.ofInt w.bits (xi.tdiv yi)))
      | .rem => if y = 0 then throw "unchecked zero divisor"
                else pure (.bits w (BitVec.ofInt w.bits (xi.tmod yi)))
      | .and => pure (.bits w (x &&& y))
      | .or => pure (.bits w (x ||| y))
      | .xor => pure (.bits w (x ^^^ y))
      | .eq => pure (.bool (x == y))
      | .ne => pure (.bool (x != y))
      | .lt => pure (.bool (xi < yi))
      | .le => pure (.bool (xi ≤ yi))
      | .gt => pure (.bool (xi > yi))
      | .ge => pure (.bool (xi ≥ yi))
      | .shl | .shr => throw "unreachable shift"
    else throw "integer width mismatch"
  | _, _ => throw "binary operand mismatch"

def safeResult (op : BinOp) (sign : Signedness) (a b : Value) (lo hi : Int) : EvalM Bool := do
  let x ← a.asInt sign
  let y ← b.asInt sign
  let result : Option Int ← match op with
    | .add => pure (some (x + y))
    | .sub => pure (some (x - y))
    | .mul => pure (some (x * y))
    | .div => if y = 0 then pure none else pure (some (x.tdiv y))
    | .rem => if y = 0 then pure none else pure (some (x.tmod y))
    | .shl | .shr =>
      match a with
      | .bits w _ =>
        let count ← b.asNat
        if count ≥ w.bits then pure none
        else pure (some (if op == .shl then x * (2 ^ count : Nat)
                          else x / (2 ^ count : Nat)))
      | _ => throw "shift requires bits"
    | _ => throw "safe requires arithmetic or shift"
  match result with
  | none => pure false
  | some z => pure (lo ≤ z && z ≤ hi)

-- Pure, closed lane operations reuse S1 definitions, not an executable callback.
def evalLane (op : LaneOp) (vs : List Value) : EvalM Value :=
  match op, vs with
  | .fromHalves, [.bits .w64 lo, .bits .w64 hi] => pure (.lane128 (hi ++ lo))
  | .low64, [.lane128 a] => pure (.bits .w64 (a.extractLsb' 0 64))
  | .high64, [.lane128 a] => pure (.bits .w64 (a.extractLsb' 64 64))
  | .splat, [.bits .w8 b] => pure (.lane128 (Showcase.splat b))
  | .eq, [.lane128 a, .lane128 b] => pure (.lane128 (veq a b))
  | .gt, [.lane128 a, .lane128 b] => pure (.lane128 (vgt a b))
  | .ge, [.lane128 a, .lane128 b] => pure (.lane128 (vge a b))
  | .and, [.lane128 a, .lane128 b] => pure (.lane128 (a &&& b))
  | .or, [.lane128 a, .lane128 b] => pure (.lane128 (a ||| b))
  | .bic, [.lane128 a, .lane128 b] => pure (.lane128 (a &&& ~~~b))
  | .not, [.lane128 a] => pure (.lane128 (~~~a))
  | .tbl, [.lane128 a, .lane128 b] => pure (.lane128 (Showcase.tbl a b))
  | .shrn4, [.lane128 a] => pure (.bits .w64 (Showcase.shrn4 a))
  | .extract i, [.lane128 a] => pure (.bits .w8 (Showcase.lane a i.val))
  | .shr k, [.lane128 a] => pure (.lane128 (vshr a k.val))
  | .ext k, [.lane128 a, .lane128 b] => pure (.lane128 (vext a b k.val))
  | _, _ => throw "lane operands/arity mismatch"

mutual
 def eval (f : Frame) (s : State) : Expr → EvalM Value
  | .local n => f.read s n
  | .lit v => pure v
  | .len n => do
    let b ← f.buffer n
    if b.length < 2^64 then pure (.bits .w64 (BitVec.ofNat 64 b.length))
    else throw "descriptor length overflows"
  | .unary op sign e => do evalUnary op sign (← eval f s e)
  | .binary op sign a b => do
    let x ← eval f s a
    let y ← eval f s b
    evalBinary op sign x y
  | .andThen a b => do
    if ← (← eval f s a).asBool then eval f s b >>= fun v => do pure (.bool (← v.asBool))
    else pure (.bool false)
  | .orElse a b => do
    if ← (← eval f s a).asBool then pure (.bool true)
    else eval f s b >>= fun v => do pure (.bool (← v.asBool))
  | .boolNot e => do pure (.bool (!(← (← eval f s e).asBool)))
  | .cast w sign e => do pure (.bits w (BitVec.ofInt w.bits (← (← eval f s e).asInt sign)))
  | .inRange sign e lo hi => do
    let x ← (← eval f s e).asInt sign
    pure (.bool (lo ≤ x && x ≤ hi))
  | .safe op sign a b lo hi => do
    let x ← eval f s a
    let y ← eval f s b
    pure (.bool (← safeResult op sign x y lo hi))
  | .lane op args => do evalLane op (← evalList f s args)
 def evalList (f : Frame) (s : State) : List Expr → EvalM (List Value)
  | [] => pure []
  | a :: rest => do
    let x ← eval f s a
    let xs ← evalList f s rest
    pure (x :: xs)
end

/-- Rank signs come from typed locals or explicit operations, never bit inspection. -/
def rankSign (f : Frame) : Expr → EvalM Signedness
  | .local n => do
    match (← f.binding n).decl.ty with
    | .int _ sign _ => pure sign
    | _ => throw "rank must be integer"
  | .lit (.bits _ _) | .len _ => pure .unsigned
  | .unary op sign _ => pure (if op == .ctz || op == .clz then .unsigned else sign)
  | .binary _ sign _ _ | .cast _ sign _ => pure sign
  | .lane .shrn4 _ | .lane .low64 _ | .lane .high64 _ | .lane (.extract _) _ => pure .unsigned
  | _ => throw "rank must be integer"

def evalBool (f : Frame) (s : State) (e : Expr) : EvalM Bool :=
  eval f s e >>= Value.asBool

def Program.function (p : Program) (name : Name) : EvalM Function :=
  (p.functions.find? (·.name == name)).toExcept ("unknown function: " ++ name)

def Program.layout (p : Program) (name : Name) : EvalM Layout :=
  (p.layouts.find? (·.name == name)).toExcept ("unknown layout: " ++ name)

def Ty.bytes : Ty → Nat
  | .bool => 1 | .int w _ _ => w.bits / 8 | .lane128 => 16

def Ty.read (ty : Ty) (m : Mem) (addr : Addr) : Value :=
  match ty with
  | .bool => .bool (m addr != 0)
  | .int w _ _ => .bits w ((m.readLE addr (w.bits / 8)).setWidth w.bits)
  | .lane128 => .lane128 (m.readLE addr 16)

def Value.write (v : Value) (m : Mem) (addr : Addr) : Mem :=
  match v with
  | .bool b => m.writeLE addr 1 (if b then 1 else 0)
  | .bits w b => m.writeLE addr (w.bits / 8) (b.setWidth (8 * (w.bits / 8)))
  | .lane128 b => m.writeLE addr 16 b

def Layout.valid (l : Layout) : Bool :=
  l.stride > 0 && l.alignment > 0 && l.stride % l.alignment == 0 &&
  l.fields.all (fun f => f.ty.valid && f.offset + f.ty.bytes ≤ l.stride) &&
  (l.fields.map (·.name)).eraseDups.length == l.fields.length &&
  l.fields.all (fun a => l.fields.all (fun b => a.name == b.name ||
    a.offset + a.ty.bytes ≤ b.offset || b.offset + b.ty.bytes ≤ a.offset))

/-- Initialized byte tests and writes never use a wrapped range. -/
def initializedRange (s : State) (addr : Addr) (bytes : Nat) : Bool :=
  (List.range bytes).all (fun i => s.initialized (addr + BitVec.ofNat 64 i))

def State.markInitialized (s : State) (addr : Addr) (bytes : Nat) : State :=
  { s with initialized := fun a =>
    (addr.toNat ≤ a.toNat && a.toNat < addr.toNat + bytes) || s.initialized a }

/-- Check the whole field before touching memory, including lane stores. -/
def accessAddress (p : Program) (f : Frame) (s : State) (buffer : Name)
    (index : Expr) (field : Name) (write : Bool) : EvalM (Buffer × Field × Addr × Bool) := do
  let b ← f.buffer buffer
  let l ← p.layout b.layout
  if !l.valid then throw "invalid layout"
  let fld ← (l.fields.find? (·.name == field)).toExcept "unknown field"
  let i ← (← eval f s index).asNat
  let a := b.base.toNat + i * l.stride + fld.offset
  let addr := BitVec.ofNat 64 a
  let ok := i < b.length && b.base.toNat + b.length * l.stride ≤ 2^64 &&
    b.base.toNat % l.alignment == 0 && a + fld.ty.bytes ≤ 2^64 &&
    (if write then b.writable && b.role != .source && b.role != .constant
     else initializedRange s addr fld.ty.bytes)
  pure (b, fld, addr, ok)

/-- A lane access checks all sixteen bytes before reading/writing any of them. -/
def laneAddress (p : Program) (f : Frame) (s : State) (buffer : Name)
    (offset : Expr) (write : Bool) : EvalM (Buffer × Addr × Bool) := do
  let b ← f.buffer buffer
  let l ← p.layout b.layout
  if !l.valid then throw "invalid layout"
  let i ← (← eval f s offset).asNat
  let address := b.base.toNat + i
  let addr := BitVec.ofNat 64 address
  let ok := i + 16 ≤ b.length * l.stride &&
    b.base.toNat + b.length * l.stride ≤ 2^64 && address + 16 ≤ 2^64 &&
    b.base.toNat % l.alignment == 0 &&
    (if write then b.writable && b.role != .source && b.role != .constant
     else initializedRange s addr 16)
  pure (b, addr, ok)

end Validator.Showcase.FragmentV1
