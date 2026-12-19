-- @ref LLP 0049.017.011#checking-the-k-caller
-- Successful source executions only. Inputs are ABI words. A caller
-- lends views by their addresses. An inner call sees all earlier edits.
namespace Laser.Portable.Compose

structure Field where
  name : List Nat
  offset : Nat
  bytes : Nat
  deriving DecidableEq

inductive Layout where
  | scalar (bytes : Nat)
  | record (name : List Nat) (size align : Nat) (fields : List Field)
  deriving DecidableEq

def fits (bytes x : Nat) : Bool :=
  match bytes with
  | 4 => decide (x < 4294967296)
  | 8 => decide (x < 18446744073709551616)
  | _ => false

def fieldsFit : List Field → List Nat → Bool
  | [], [] => true
  | f::fs, x::xs => fits f.bytes x && fieldsFit fs xs
  | _, _ => false

def Layout.accepts : Layout → List Nat → Bool
  | .scalar n, [x] => fits n x
  | .record _ _ _ fs, xs => fieldsFit fs xs
  | _, _ => false

structure Event where
  name : List Nat
  inputs : List Nat
  writes : List (Nat × Nat)
  result : Nat
  deriving DecidableEq

structure World where
  memory : Memory
  budgets : List Nat
  events : List Event

-- A single logical value has one scalar or a list of its fields in
-- declaration order. Padding and temporary result slots are unobservable.
structure Function where
  name : List Nat
  params : List Param
  layout : Layout
  exported : Bool
  body : World → Locals → List Nat → Option (World × List Nat)

def Function.invoke (f : Function) (w : World) (xs : List Nat) : Option (World × List Nat) := do
  guard (xs.length = output f.params)
  let (v,ys) ← f.body w (initial (fun i => xs[i]?.getD 0) f.params 0) xs
  guard (f.layout.accepts ys)
  return (v,ys)

-- Opt in with open Laser.Portable.Compose. A private abbreviation can
-- reduce to this rule after the client unfolds caller. It never unfolds
-- an opaque provider or assumes its result.
@[scoped simp] theorem evalBody (name params layout exported body w xs) :
    (Function.mk name params layout exported body).invoke w xs =
    (do guard (List.length xs = output params)
        let (v,ys) ← body w (initial (fun i => xs[i]?.getD 0) params 0) xs
        guard (layout.accepts ys)
        return (v,ys)) := rfl

@[scoped simp] theorem wordSmall (x : Nat) : word x < 4294967296 := Nat.mod_lt _ (by decide)
@[scoped simp] theorem wordWord (x : Nat) : word (word x) = word x := Nat.mod_mod _ _
@[scoped simp] theorem lowWide (x : Nat) : word (longWord x) = word x :=
  Nat.mod_mod_of_dvd _ (by decide : 4294967296 ∣ 18446744073709551616)

theorem Function.invoked {f : Function} {w args v ys}
    (count : List.length args = output f.params)
    (size : f.layout.accepts ys = true)
    (step : f.body w (initial (fun i => args[i]?.getD 0) f.params 0) args = some (v,ys)) :
    f.invoke w args = some (v,ys) := by
  simp [invoke,guard,count,step,size]

theorem Function.result {f : Function} {w args v ys}
    (ok : f.invoke w args = some (v,ys)) : f.layout.accepts ys = true := by
  unfold invoke at ok
  simp only [guard,Bind.bind,Option.bind_eq_some_iff] at ok
  obtain ⟨_,_,⟨r,xs⟩,_,_,good,res⟩ := ok
  cases Option.some.inj res
  split at good
  · assumption
  · contradiction

def collect (m : Memory) : Outcome → Option (Memory × List (Nat × Nat) × Nat)
  | .limit | .stuck => none
  | .value n => some (m,[],n)
  | .wrote p x rest => do
    let (last,edits,y) ← collect (update m p x) rest
    return (last,(p,x)::edits,y)

def leaf (d : Definition) : Function :=
  ⟨d.name,d.params,.scalar (if d.wideResult then 8 else 4),true,fun w s xs => do
    let k::rest := w.budgets | none
    let (m,edits,y) ← collect w.memory (run w.memory k s d.body)
    return (⟨m,rest,w.events ++ [⟨d.name,xs,edits,y⟩]⟩,[y])⟩

inductive Argument where
  | u32 (x : Expr)
  | u64 (x : Expr)
  | read (slot : Nat)
  | edit (slot : Nat)

def Argument.words (s : Locals) : Argument → Option (List Nat)
  | .u32 x | .u64 x => do return [← x.eval s]
  | .read i => match s i with
    | some (.view p n) | some (.edit p n) => some [p,n]
    | _ => none
  | .edit i => match s i with
    | some (.edit p n) => some [p,n]
    | _ => none

-- Preserve the loan mode even after lowering both kinds of slice to
-- two words. A read loan cannot satisfy an edit parameter.
def compatible : List Argument → List Param → Bool
  | [], [] => true
  | .edit _ :: as, .edit _ :: ps
  | .read _ :: as, .view _ :: ps
  | .u32 _ :: as, .scalar _ :: ps
  | .u64 _ :: as, .long _ :: ps => compatible as ps
  | _, _ => false

-- Inputs at the outer edge must already be disjoint for editing.
-- No subviews are constructed here, so distinct slots suffice inside.
def free (id : Nat) (write : Bool) : List Argument → Bool
  | [] => true
  | .read i :: rest => (!write || id != i) && free id write rest
  | .edit i :: rest => id != i && free id write rest
  | _ :: rest => free id write rest

def distinct : List Argument → Bool
  | [] => true
  | .read i :: rest => free i false rest && distinct rest
  | .edit i :: rest => free i true rest && distinct rest
  | _ :: rest => distinct rest

def assign (s : Locals) : List Nat → List Nat → Option Locals
  | [], [] => some s
  | i::ids, x::xs => assign (put s i (.scalar x)) ids xs
  | _, _ => none

inductive Next where
  | resume (s : Locals)
  | done (xs : List Nat)

abbrev Action := World → Locals → Option (World × Next)

def sequence (w : World) (s : Locals) : List Action → Option (World × Next)
  | [] => some (w,.resume s)
  | a::rest => do
    let (v,next) ← a w s
    match next with
    | .done xs => return (v,.done xs)
    | .resume t => sequence v t rest

def bind (ids : List Nat) (values : List Expr) : Action := fun w s => do
  let t ← assign s ids (← values.mapM (Expr.eval s))
  return (w,.resume t)

def call (ids : List Nat) (f : Function) (args : List Argument) : Action := fun w s => do
  guard (distinct args && compatible args f.params)
  let xs ← args.mapM (Argument.words s)
  let (v,ys) ← f.invoke w xs.flatten
  return (v,.resume (← assign s ids ys))

def branch (test : Test) (yes no : List Action) : Action := fun w s => do
  sequence w s (if ← test.eval s then yes else no)

def finish (values : List Expr) : Action := fun w s => do
  return (w,.done (← values.mapM (Expr.eval s)))

def caller (name : List Nat) (params : List Param) (layout : Layout)
    (exported : Bool) (code : List Action) : Function :=
  ⟨name,params,layout,exported,fun w s _ => do
    let (v,.done xs) ← sequence w s code | none
    return (v,xs)⟩

end Laser.Portable.Compose
