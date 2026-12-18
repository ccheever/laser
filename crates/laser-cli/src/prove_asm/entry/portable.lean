-- @ref LLP 0049.019.004#connect-the-portable-loop
-- @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
-- Checked words and u32 views. Each tick consumes one
-- statement. This measures derivations, not Pilot fuel or hardware cycles.
namespace Laser.Portable

inductive Param where
  | scalar (id : Nat)
  | view (id : Nat)
  | edit (id : Nat)
  | long (id : Nat)

inductive Value where
  | scalar (n : Nat)
  | view (base length : Nat)
  | edit (base length : Nat)

abbrev Locals := Nat → Option Value
abbrev Memory := Nat → Option Nat
def word (n : Nat) := n % 4294967296
def longWord (n : Nat) := n % 18446744073709551616

def put (s : Locals) (id : Nat) (v : Value) : Locals :=
  fun j => if j = id then some v else s j

-- Pointers and u64 use X registers, u32 data and lengths use W.
def initial (regs : Nat → Nat) : List Param → Nat → Locals
  | [], _ => fun _ => none
  | .scalar id :: rest, r => put (initial regs rest (r+1)) id (.scalar (word (regs r)))
  | .long id :: rest, r => put (initial regs rest (r+1)) id (.scalar (longWord (regs r)))
  | .edit id :: rest, r =>
    put (initial regs rest (r+2)) id (.edit (regs r) (word (regs (r+1))))
  | .view id :: rest, r =>
    put (initial regs rest (r+2)) id (.view (regs r) (word (regs (r+1))))

def output : List Param → Nat
  | [] => 0
  | .scalar _ :: rest | .long _ :: rest => 1 + output rest
  | .view _ :: rest | .edit _ :: rest => 2 + output rest

inductive Math where
  | add | sub | mul | div | rem | wrapAdd | wrapSub | wrapMul
  | band | bor | bxor | shl | shr

def checked (n : Nat) := if n < 4294967296 then some n else none
def checked64 (n : Nat) := if n < 18446744073709551616 then some n else none

def Math.apply (x y : Nat) (wide : Bool) : Math → Option Nat
  | .add => if wide then checked64 (x+y) else checked (x+y)
  | .sub => if y ≤ x then some (x-y) else none
  | .mul => if wide then checked64 (x*y) else checked (x*y)
  | .div => if y = 0 then none else some (x/y)
  | .rem => if y = 0 then none else some (x%y)
  | .wrapAdd => some (if wide then longWord (x+y) else word (x+y))
  | .wrapSub => some (if wide then longWord (x+18446744073709551616-y) else word (x+4294967296-y))
  | .wrapMul => some (if wide then longWord (x*y) else word (x*y))
  | .band => some (x &&& y)
  | .bor => some (x ||| y)
  | .bxor => some (x ^^^ y)
  | .shl => some (if wide then longWord (x * 2^(y%64)) else word (x * 2^(y%32)))
  | .shr => some (x / 2^(if wide then y%64 else y%32))

inductive Expr where
  | lit (n : Nat)
  | lit64 (n : Nat)
  | widen (e : Expr)
  | narrow (e : Expr)
  | get (id : Nat)
  | length (id : Nat)
  | calc (op : Math) (a b : Expr)
  | calc64 (op : Math) (a b : Expr)

def Expr.eval (s : Locals) : Expr → Option Nat
  | .lit n => checked n
  | .lit64 n => checked64 n
  | .widen e => e.eval s
  | .narrow e => (e.eval s).map word
  | .get i => match s i with | some (.scalar n) => some n | _ => none
  | .length i => match s i with
    | some (.view _ n) | some (.edit _ n) => some n
    | _ => none
  | .calc op a b => do op.apply (← a.eval s) (← b.eval s) false
  | .calc64 op a b => do op.apply (← a.eval s) (← b.eval s) true

inductive Cmp where
  | eq | ne | lt | le | gt | ge

def Cmp.apply (x y : Nat) : Cmp → Bool
  | .eq => x == y
  | .ne => x != y
  | .lt => decide (x < y)
  | .le => decide (x ≤ y)
  | .gt => decide (x > y)
  | .ge => decide (x ≥ y)

inductive Test where
  | lit (b : Bool)
  | cmp (op : Cmp) (a b : Expr)
  | both (p q : Test)
  | either (p q : Test)

def Test.eval (s : Locals) : Test → Option Bool
  | .lit b => some b
  | .cmp op a b => do return op.apply (← a.eval s) (← b.eval s)
  | .both p q => do if ← p.eval s then q.eval s else some false
  | .either p q => do if ← p.eval s then some true else q.eval s

inductive Stmt where
  | bind (id : Nat) (x : Expr)
  | load (dst root : Nat) (index : Expr)
  | branch (cond : Test) (yes no : List Stmt)
  | loop (cond : Test) (inv : List Test) (body : List Stmt)
  | finish (x : Expr)
  | store (root : Nat) (index value : Expr)
  | counted (iv : Nat) (lo hi : Expr) (inv : List Test) (body : List Stmt)
  | leave
  -- Only the evaluator introduces these two continuation markers.
  | progress (iv i stop : Nat) (inv : List Test) (body : List Stmt)
  | again (cond : Test) (inv : List Test) (body : List Stmt)

structure Definition where
  name : List Nat
  params : List Param
  wideResult : Bool
  -- @ref LLP 0049.019.004#name-facts-in-the-source
  -- Source names up to 256 bytes. These data may be non-unique.
  bindings : List (List Nat × Nat)
  body : List Stmt

def Param.editable : Param → Bool
  | .edit _ => true
  | _ => false

def exitLoop : List Stmt → Option (List Stmt)
  | [] => none
  | (.progress ..) :: rest | (.again ..) :: rest => some rest
  | _ :: rest => exitLoop rest

def resume : List Stmt → List Stmt
  | .loop c inv body :: rest => .again c inv body :: rest
  | code => code

inductive Step where
  | next (s : Locals) (code : List Stmt)
  | done (result : Nat)
  | write (p n : Nat) (code : List Stmt)

def load (mem : Memory) (s : Locals) (root j : Nat) : Option Nat :=
  match s root with
  | some (.view base len) | some (.edit base len) =>
    if j < len then (mem (base + 4*j)).map word else none
  | _ => none

def update (mem : Memory) (p x : Nat) : Memory :=
  fun q => if q = p then some x else mem q

def tick (mem : Memory) (s : Locals) : List Stmt → Option Step
  | [] => none
  | .bind id x :: rest => do return .next (put s id (.scalar (← x.eval s))) rest
  | .load dst root index :: rest => do
    let n ← load mem s root (← index.eval s)
    return .next (put s dst (.scalar n)) rest
  | .branch cond yes no :: rest => do
    return .next s ((if ← cond.eval s then yes else no) ++ rest)
  | .loop cond inv body :: rest | .again cond inv body :: rest => do
    if ← cond.eval s then
      if inv.all (fun p => p.eval s == some true) then
        return .next s (body ++ .again cond inv body :: rest)
      none
    else return .next s rest
  | .finish x :: _ => do return .done (← x.eval s)
  | .store root idx val :: rest => do
    let some (.edit base len) := s root | none
    let j ← idx.eval s
    if j < len then return .write (base+4*j) (← checked (← val.eval s)) rest
    none
  | .counted iv lo hi inv body :: rest => do
    return .next s (.progress iv (← lo.eval s) (← hi.eval s) inv body :: rest)
  | .progress iv i stop inv body :: rest => do
    if i < stop then
      let t := put s iv (.scalar i)
      if inv.all (fun p => p.eval t == some true) then
        return .next t (body ++ .progress iv (i+1) stop inv body :: rest)
      none
    else return .next s rest
  | .leave :: rest => do return .next s (← exitLoop rest)

inductive Outcome where
  | limit | stuck | value (n : Nat)
  | wrote (p x : Nat) (rest : Outcome)
  deriving DecidableEq

def run (mem : Memory) : Nat → Locals → List Stmt → Outcome
  | 0, _, _ => .limit
  | fuel+1, s, code =>
    match tick mem s code with
    | none => .stuck
    | some (.done n) => .value n
    | some (.next t more) => run mem fuel t more
    | some (.write p x more) => .wrote p x (run (update mem p x) fuel s more)

def Outcome.complete : Outcome → Bool
  | .limit => false
  | .wrote _ _ rest => rest.complete
  | _ => true

-- A completed prefix remains completed under any larger allowance.
theorem stable {mem s code fuel} (h : (run mem fuel s code).complete = true) (extra : Nat) :
    run mem (fuel+extra) s code = run mem fuel s code := by
  induction fuel generalizing s code mem with
  | zero => contradiction
  | succ fuel ih =>
    rw [Nat.succ_add, run, run]
    rw [run] at h
    cases e : tick mem s code with
    | none => rfl
    | some step =>
      cases step with
      | done => rfl
      | next t more => exact ih (by rw [e] at h; exact h)
      | write p x more =>
        exact congrArg (Outcome.wrote p x) (ih (by rw [e] at h; exact h))
end Laser.Portable
