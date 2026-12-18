-- @ref LLP 0049.019.004#connect-the-portable-loop
-- Read-only u32 fragment of elaborated K. Each tick consumes one
-- statement. This measures derivations, not Pilot fuel or hardware cycles.
namespace Laser.Portable

inductive Param where
  | scalar (id : Nat)
  | view (id : Nat)

inductive Value where
  | scalar (n : Nat)
  | view (base length : Nat)

abbrev Locals := Nat → Option Value
abbrev Memory := Nat → Option Nat
def word (n : Nat) := n % 4294967296

def put (s : Locals) (id : Nat) (v : Value) : Locals :=
  fun j => if j = id then some v else s j

-- View pointers use X registers, scalar data and lengths use W.
def initial (regs : Nat → Nat) : List Param → Nat → Locals
  | [], _ => fun _ => none
  | .scalar id :: rest, r => put (initial regs rest (r+1)) id (.scalar (word (regs r)))
  | .view id :: rest, r =>
    put (initial regs rest (r+2)) id (.view (regs r) (word (regs (r+1))))

def output : List Param → Nat
  | [] => 0
  | .scalar _ :: rest => 1 + output rest
  | .view _ :: rest => 2 + output rest

inductive Math where
  | add | sub | mul | div | rem | wrapAdd | wrapSub | wrapMul
  | band | bor | bxor | shl | shr

def checked (n : Nat) := if n < 4294967296 then some n else none

def Math.apply (x y : Nat) : Math → Option Nat
  | .add => checked (x+y)
  | .sub => if y ≤ x then some (x-y) else none
  | .mul => checked (x*y)
  | .div => if y = 0 then none else some (x/y)
  | .rem => if y = 0 then none else some (x%y)
  | .wrapAdd => some (word (x+y))
  | .wrapSub => some (word (x+4294967296-y))
  | .wrapMul => some (word (x*y))
  | .band => some (x &&& y)
  | .bor => some (x ||| y)
  | .bxor => some (x ^^^ y)
  | .shl => some (word (x * 2^(y%32)))
  | .shr => some (x / 2^(y%32))

inductive Expr where
  | lit (n : Nat)
  | get (id : Nat)
  | length (id : Nat)
  | calc (op : Math) (a b : Expr)

def Expr.eval (s : Locals) : Expr → Option Nat
  | .lit n => checked n
  | .get i => match s i with | some (.scalar n) => some n | _ => none
  | .length i => match s i with | some (.view _ n) => some n | _ => none
  | .calc op a b => do op.apply (← a.eval s) (← b.eval s)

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

inductive Step where
  | next (s : Locals) (code : List Stmt)
  | done (result : Nat)

def load (mem : Memory) (s : Locals) (root j : Nat) : Option Nat := do
  let some (.view base len) := s root | none
  if j < len then return word (← mem (base + 4*j))
  none

def tick (mem : Memory) (s : Locals) : List Stmt → Option Step
  | [] => none
  | .bind id x :: rest => do return .next (put s id (.scalar (← x.eval s))) rest
  | .load dst root index :: rest => do
    let n ← load mem s root (← index.eval s)
    return .next (put s dst (.scalar n)) rest
  | .branch cond yes no :: rest => do
    return .next s ((if ← cond.eval s then yes else no) ++ rest)
  | .loop cond inv body :: rest => do
    if ← cond.eval s then
      if inv.all (fun p => p.eval s == some true) then
        return .next s (body ++ .loop cond inv body :: rest)
      none
    else return .next s rest
  | .finish x :: _ => do return .done (← x.eval s)

inductive Outcome where
  | limit | stuck | value (n : Nat)
  deriving DecidableEq

def run (mem : Memory) : Nat → Locals → List Stmt → Outcome
  | 0, _, _ => .limit
  | fuel+1, s, code =>
    match tick mem s code with
    | none => .stuck
    | some (.done n) => .value n
    | some (.next t more) => run mem fuel t more

-- A completed prefix remains completed under any larger allowance.
theorem stable {mem s code fuel} (h : run mem fuel s code ≠ .limit) (extra : Nat) :
    run mem (fuel+extra) s code = run mem fuel s code := by
  induction fuel generalizing s code with
  | zero => exact False.elim (h rfl)
  | succ fuel ih =>
    rw [Nat.succ_add, run, run]
    rw [run] at h
    cases e : tick mem s code with
    | none => rfl
    | some step =>
      cases step with
      | done => rfl
      | next t more => exact ih (by rw [e] at h; exact h)
end Laser.Portable
