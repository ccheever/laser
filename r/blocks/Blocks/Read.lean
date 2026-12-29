import Blocks.Checker
import Blocks.Arm
/-!
# A loop with its blocks, as text

`lower.py` writes it. An expression has its name first, and then its parts. This is not proved, but what is read here is what gets judged,
and what gets printed as C.
-/
namespace Blocks

/-- The loop, and how many variables and pieces of memory there are. -/
structure Program where
  Γ : Sig
  loop : Loop Γ
  vars : Nat
  mems : Nat

abbrev P := StateT (List String) (Except String)

def word : P String := do
  match ← get with
  | [] => throw "the program ends too early"
  | w :: r => set r; return w

def num : P Nat := do
  let w ← word
  match w.toNat? with
  | some n => return n
  | none => throw s!"{w} is no number"

def expect (s : String) : P Unit := do
  let w ← word
  if w ≠ s then throw s!"{w} instead of {s}"

def as (v : Nat) (e : (w : Nat) × Ex Γ w) : P (Ex Γ v) :=
  if h : e.1 = v then return h ▸ e.2 else throw s!"{e.1} bits instead of {v}"

partial def expr (Γ : Sig) : P ((w : Nat) × Ex Γ w) := do
  let two (f : {w : Nat} → Ex Γ w → Ex Γ w → (v : Nat) × Ex Γ v) : P ((w : Nat) × Ex Γ w) := do
    let ⟨w, a⟩ ← expr Γ
    return f a (← as w (← expr Γ))
  match ← word with
  | "lit" => let w ← num; return ⟨w, .lit (BitVec.ofNat w (← num))⟩
  | "var" => let x ← num; return ⟨_, .var x⟩
  | "tmp" => let x ← num; return ⟨_, .tmp x⟩
  | "turn" => return ⟨_, .turn⟩
  | "len" => return ⟨_, .len (← num)⟩
  | "add" => two fun a b => ⟨_, .bin .add a b⟩
  | "sub" => two fun a b => ⟨_, .bin .sub a b⟩
  | "mul" => two fun a b => ⟨_, .bin .mul a b⟩
  | "and" => two fun a b => ⟨_, .bin .and a b⟩
  | "or" => two fun a b => ⟨_, .bin .or a b⟩
  | "xor" => two fun a b => ⟨_, .bin .xor a b⟩
  | "eq" => two fun a b => ⟨_, .eq a b⟩
  | "lt" => two fun a b => ⟨_, .lt a b⟩
  | "pick" => let c ← as 1 (← expr Γ); two fun a b => ⟨_, .pick c a b⟩
  | "cut" => let s ← num; let v ← num; let ⟨_, a⟩ ← expr Γ; return ⟨_, .cut s v a⟩
  | "join" => let ⟨_, a⟩ ← expr Γ; return ⟨_, .join a⟩
  | "half" => let v ← num; return ⟨_, .half v (← as (v + v) (← expr Γ))⟩
  | "cat" => let ⟨_, a⟩ ← expr Γ; let ⟨_, b⟩ ← expr Γ; return ⟨_, .cat a b⟩
  | "mix" => let n ← num; let m ← num; let t ← (List.replicate m ()).mapM fun _ => num; two fun a b => ⟨_, .mix n t a b⟩
  | "any" => let n ← num; return ⟨_, .any n (← as 1 (← expr Γ))⟩
  | "sum" => let n ← num; let ⟨_, a⟩ ← expr Γ; return ⟨_, .sum n a⟩
  | "first" => let n ← num; let v ← num; return ⟨_, .first n v (← as 1 (← expr Γ))⟩
  | w => throw s!"{w} is no expression"

def bit (Γ : Sig) : P (Ex Γ 1) := do as 1 (← expr Γ)

/-- Steps, until a word that is none. -/
partial def steps' (Γ : Sig) : P (List (Step Γ)) := do
  let some w := (← get).head? | throw "the program ends too early"
  unless ["tmp", "load", "need", "set", "store", "ret"].contains w do return []
  let _ ← word
  let s : Step Γ ← match w with
    | "tmp" => let x ← num; let n ← num; pure (.tmp x n (← as _ (← expr Γ)))
    | "load" =>
      let on ← bit Γ; let l ← num; let x ← num; let n ← num; let p ← num; let off ← num
      if h : Γ.mem p = Γ.tmp x then pure (.load on l x n p off h) else throw "a load of another size"
    | "need" => let on ← bit Γ; let l ← num; pure (.need on l (← bit Γ))
    | "set" => let on ← bit Γ; let x ← num; pure (.set on x (← as _ (← expr Γ)))
    | "store" => let on ← bit Γ; let l ← num; let p ← num; let n ← num; let off ← num; pure (.store on l p n off (← as _ (← expr Γ)))
    | _ => let on ← bit Γ; pure (.ret on (← as _ (← expr Γ)))
  return s :: (← steps' Γ)

partial def parts (Γ : Sig) : P (List (Nat × Option (List (Step Γ))) × Bool) := do
  match ← word with
  | "block" => let k ← num; let b ← steps' Γ; let (r, e) ← parts Γ; return ((k, some b) :: r, e)
  | "own" => let k ← num; let (r, e) ← parts Γ; return ((k, none) :: r, e)
  | "early" => return ([], true)
  | "end" => return ([], false)
  | w => throw s!"{w} is no part of a loop"

def widths (name : String) : P (Nat × (Nat → Nat)) := do
  expect name
  let n ← num
  let l ← (List.replicate n ()).mapM fun _ => num
  let a := l.toArray
  return (n, fun x => a.getD x 1)

def program : P Program := do
  let (vars, var) ← widths "vars"; let (_, tmp) ← widths "tmps"; let (mems, mem) ← widths "mems"
  expect "gives"
  let Γ := Arm.withRegs { var, tmp, mem, ret := ← num }
  expect "first"
  let first ← num
  expect "body"
  let body ← steps' Γ
  let (parts, early) ← parts Γ
  return { Γ, loop := { body, first, parts, early }, vars, mems }

/-- Of a text, and what is left of it. -/
def reading (p : P α) (text : String) : Except String (α × List String) :=
  p.run ((text.split (·.isWhitespace)).toList.map (·.toString) |>.filter (· ≠ ""))

def read (text : String) : Except String Program := (·.1) <$> reading program text

end Blocks
