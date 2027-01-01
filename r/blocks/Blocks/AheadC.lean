import Blocks.Ahead
import Blocks.Print
import Blocks.Read
/-!
# The C for `ahead`, and the text that it is read from

**This file is trusted**, like `Ahead.lean`: the C has to do what `ahead` says. It is printed from what `takes` has looked at, and only if that says yes.

The text of an operation goes into the C as it is, with `$0` and `$1` for its arguments, and a backtick for a blank. It has to be a function of these two and nothing else, and `own.py`, which
writes it, has to make sure of that. So does the loop as it was written have to be the one in this text: that is tested by `tests/loops.py`.
-/
namespace Ahead
open Blocks (P word num expect turnsC)

/-- A loop with the C types of its variables, elements and values. A piece also has the distance between two elements, or `0` if they lie side by side. -/
structure Program where
  name : String
  vars : Array String
  pieces : Array (String × String)
  tmps : Array String
  sizes : List (Nat × Bool)
  body : List Step

partial def expr : P Ex := do
  match ← word with
  | "lit" => return .lit (← num)
  | "var" => return .var (← num)
  | "tmp" => return .tmp (← num)
  | "turn" => return .turn
  | "low" => let w ← num; return .low w (← expr)
  | "pick" => let c ← expr; let a ← expr; return .pick c a (← expr)
  | "op" => let w ← num; let t ← word; let a ← expr; return .op w t a (← expr)
  | w => throw s!"{w} is no expression"

def far : P Int := do
  let w ← word
  match w.toInt? with | some n => return n | none => throw s!"{w} is no distance"

partial def steps' : P (List Step) := do
  let s ← match ← word with
    | "tmp" => let x ← num; pure (.tmp x (← expr))
    | "load" => let x ← num; let p ← num; pure (.load x p (← far))
    | "stop" => let w ← num; pure (.stop w (← expr))
    | "set" => let x ← num; pure (.set x (← expr))
    | "add" => let x ← num; let w ← num; let v ← num; pure (.add x w v (← expr))
    | "store" => let p ← num; let o ← far; pure (.store p o (← expr))
    | "end" => return []
    | w => throw s!"{w} is no step"
  return s :: (← steps')

def some' (name : String) (one : P α) : P (List α) := do
  expect name
  (List.replicate (← num) ()).mapM fun _ => one

partial def programs : P (List Program) := do
  if (← get).isEmpty then return []
  expect "ahead"
  let name ← word
  let vars ← some' "vars" word
  let pieces ← some' "pieces" do return (← word, ← word)
  let tmps ← some' "tmps" word
  let sizes ← some' "sizes" do return (← num, (← num) == 1)
  let body ← steps'
  return { name, vars := vars.toArray, pieces := pieces.toArray, tmps := tmps.toArray, sizes, body } :: (← programs)

/-! ## The C -/

abbrev Pr := Except String

def width (t : String) : Option Nat := [("bool", 1), ("u8", 8), ("u16", 16), ("u32", 32), ("u64", 64)].lookup t

/-- How a variable is called: in a block, one that changes there has a copy. And whether `i` has a `j` beside it. Where a turn works with its number, that is `c`, which is `i`, but C doesn't know that: see `NOTHING_` in rt.h. -/
structure Env where
  p : Program
  var : Nat → String
  turn : String
  count : String

/-- Is this a word without a sign? Only then is its value in C the number that it is in `Ahead.lean`, so only then can its lowest bits be meant. -/
def Ex.natural (p : Program) : Ex → Bool
  | lit _ | turn | low .. => true
  | .var x => (width (p.vars.getD x "")).isSome
  | .tmp x => (width (p.tmps.getD x "")).isSome
  | pick _ a b => a.natural p && b.natural p
  | op w .. => w ≠ 0

def Ex.c (env : Env) : Ex → Pr String
  | lit v => if v < 2 ^ 64 then return s!"{v}ull" else throw "a number of more than 64 bits"
  | .var x => if x < env.p.vars.size then return env.var x else throw s!"var {x} is not there"
  | .tmp x => if x < env.p.tmps.size then return s!"t{x}" else throw s!"tmp {x} is not there"
  | turn => return s!"((u64)({env.count}))"
  | low w a => do
    unless a.natural env.p do throw "the lowest bits of something that is no plain word"
    match w with
    | 1 => return s!"((bool)({← a.c env} & 1))"
    | 8 | 16 | 32 | 64 => return s!"((u{w}){← a.c env})"
    | _ => if w < 64 then return s!"({← a.c env} & {2 ^ w - 1}ull)" else throw s!"{w} bits"
  | pick c a b => do
    unless c.natural env.p do throw "a choice by something that is no plain word"
    return s!"({← c.c env} ? {← a.c env} : {← b.c env})"
  | op w t a b => do
    let c := ((t.replace "`" " ").replace "$0" (← a.c env)).replace "$1" (← b.c env)
    match w with
    | 0 => return c
    | 1 => return s!"((bool)({c}))"
    | 8 | 16 | 32 | 64 => return s!"((u{w})({c}))"
    | _ => throw s!"{w} bits"

def Program.type (p : Program) (q : Nat) : Pr String := if h : q < p.pieces.size then return p.pieces[q].1 else throw s!"piece {q} is not there"

/-- Element `i + off` of a piece. -/
def Program.element (p : Program) (turn : String) (q : Nat) (off : Int) : Pr String := do
  let at' := s!"{turn} + {off}"
  let t ← p.type q
  let far := (p.pieces.getD q ("", "")).2
  if far = "0" then return s!"m{q}[{at'}]" else return s!"*({t}_ *)((u8 *)m{q} + ({at'}) * (i64){far})"

/-- One line for one step. `aside` says that this is in a block. -/
def Step.c (env : Env) (aside : Bool) : Step → Pr String
  | tmp x e => do if h : x < env.p.tmps.size then return s!"const {env.p.tmps[x]} t{x} = {← e.c env};" else throw s!"tmp {x} is not there"
  | load x p off => do
    let t ← env.p.type p
    if env.p.tmps.getD x "" ≠ t then throw "a load of another type"
    return s!"const {t} t{x} = {← env.p.element env.turn p off};"
  | stop w c => do
    unless aside do throw "nothing stops here"
    unless c.natural env.p ∧ [8, 16, 32, 64].contains w do throw "a flag that is no plain word"
    return s!"bad{w} |= (u{w}){← c.c env};"
  | set x e => do return s!"{← (Ex.var x).c env} = {← e.c env};"
  | add x w v e => do
    unless aside ∧ [8, 16, 32, 64].contains v ∧ w ≠ 1 ∧ width (env.p.vars.getD x "") = some w ∧ e.natural env.p do throw "a sum of something that is no plain word"
    return s!"part{x} += (u{v}){← e.c env};"
  | store p off e => do
    let _ ← env.p.type p
    if aside then return s!"new{p}[j] = {← e.c env};" else return s!"{← env.p.element env.turn p off} = {← e.c env};"

def Ex.tmps : Ex → List Nat
  | .tmp x => [x] | low _ a => a.tmps | pick c a b => c.tmps ++ a.tmps ++ b.tmps | op _ _ a b => a.tmps ++ b.tmps | _ => []

/-- No step uses a value before it is there, and none is there twice. -/
def checked (body : List Step) : Pr Unit := do
  let mut have' : List Nat := []
  for s in body do
    let (new, used) : List Nat × List Nat := match s with
      | .tmp x e => ([x], e.tmps) | .load x _ _ => ([x], []) | .stop _ e | .set _ e | .add _ _ _ e | .store _ _ e => ([], e.tmps)
    for x in used do unless have'.contains x do throw s!"tmp {x} is used too early"
    for x in new do if have'.contains x then throw s!"tmp {x} twice"
    have' := new ++ have'

def Ex.counts : Ex → Bool
  | turn => true | low _ a => a.counts | pick c a b => c.counts || a.counts || b.counts | op _ _ a b => a.counts || b.counts | _ => false
def Step.counts : Step → Bool | tmp _ e | stop _ e | set _ e | add _ _ _ e | store _ _ e => e.counts | load .. => false

def changed (body : List Step) (x : Nat) : Bool := body.any fun | .set y _ => x = y | _ => false
def Step.flag : Step → Option Nat | stop w _ => some w | _ => none

def blockC (p : Program) (k : Nat) (up : String) : Pr (List String) := do
  let xs := List.range p.vars.size
  let sets := xs.filter (changed p.body)
  let sums := (p.body.filterMap Step.sum).eraseDups
  let stores := p.body.filterMap fun | .store q off _ => some (q, off) | _ => none
  let flags := (p.body.filterMap Step.flag).eraseDups
  let env : Env := { p, var := fun x => if changed p.body x then s!"w{x}" else s!"v{x}", turn := "i + j", count := "c + j" }
  let all := flags.map (s!"bad{·}") ++ sums.map (s!"over{·.1}")
  return (if p.body.any Step.counts then ["const i64 c = i + NOTHING_;"] else []) ++ flags.map (fun w => s!"u{w} bad{w} = 0;") ++ sets.map (fun x => s!"{p.vars.getD x ""} w{x} = v{x};") ++ sums.map (fun (x, _, v) => s!"u{v} part{x} = 0;")
    ++ (← stores.mapM fun (q, _) => return s!"{← p.type q} new{q}[{k}];")
    ++ [turnsC k ++ "{"] ++ (← p.body.mapM (Step.c env true)) ++ ["}"]
    ++ sums.map (fun (x, w, _) => s!"u{w} all{x}; const bool over{x} = __builtin_add_overflow(v{x}, part{x}, &all{x});")
    ++ (if all.isEmpty then [] else [s!"if ({" | ".intercalate all}) {up};"])
    ++ sets.map (fun x => s!"v{x} = w{x};") ++ sums.map (fun (x, _, _) => s!"v{x} = all{x};")
    ++ (← stores.mapM fun (q, off) => do
      if (p.pieces.getD q ("", "")).2 = "0" then return s!"memcpy(m{q} + i + {off}, new{q}, sizeof new{q});"
      else return s!"{turnsC k}{← p.element "i + j" q off} = new{q}[j];")

/-- Nothing can stop, so all turns are one block, and what they write goes to its place at once. The loop is there twice, as C takes another way if it knows how many turns there are: see `KNOWN_` in rt.h. -/
def calmC (p : Program) : Pr (List String) := do
  let counts := p.body.any Step.counts
  let all := [s!"for (; i < last; i++{if counts then ", c++" else ""}) \{"] ++ (← p.body.mapM (Step.c { p, var := (s!"v{·}"), turn := "i", count := "c" } false)) ++ ["}"]
  return (if counts then ["i64 c = i + NOTHING_;"] else []) ++ ["if (KNOWN_(last - i)) { LATER_"] ++ all ++ ["} else"] ++ all

def sizesC (p : Program) : Pr (List String) := do
  return (← p.sizes.mapM fun (k, once) => do
    return [s!"{if once then "if" else "while"} (last - i >= {k}) \{"] ++ (← blockC p k (if once then "goto out" else "break")) ++ [s!"i += {k}; }"]).flatten

def aheadC (p : Program) : Pr String := do
  unless takes p.body p.sizes do throw "this loop does not fit"
  checked p.body
  let xs := List.range p.vars.size
  let back := xs.filter fun x => changed p.body x || p.body.any fun | .add y .. => x = y | _ => false
  let writes (q : Nat) : Bool := p.body.any fun | .store r _ _ => q = r | _ => false
  let params := ["i64 i", "i64 last"] ++ xs.map (fun x => if back.contains x then s!"{p.vars.getD x ""} *v{x}_" else s!"const {p.vars.getD x ""} v{x}")
    ++ (← (List.range p.pieces.size).mapM fun q => do return s!"{if writes q then "" else "const "}{← p.type q}_ *restrict m{q}, i64 len{q}")
  let rooms := (p.body.filterMap Step.place).eraseDups.map fun (q, off) =>
    (if off < 0 then s!"if (i + {off} < 0) return i; " else "") ++ s!"if (len{q} - {off} < last) last = len{q} - {off};"
  let blocks ← if calm p.body then calmC p else sizesC p
  return "\n".intercalate ([s!"i64 {p.name}({", ".intercalate params}) \{"] ++ back.map (fun x => s!"{p.vars.getD x ""} v{x} = *v{x}_;") ++ rooms ++ blocks
    ++ ["out:;"] ++ back.map (fun x => s!"*v{x}_ = v{x};") ++ ["return i;", "}", ""])

def read (text : String) : Except String (List Program) :=
  (·.1) <$> programs.run ((text.split (·.isWhitespace)).toList.map (·.toString) |>.filter (· ≠ ""))

/-- For each loop a line that says `yes`, its name and how many lines of C follow, or `no`, its name and why. -/
def answers (text : String) : Except String (List String) := do
  return (← read text).map fun p => match aheadC p with
    | .ok c => s!"yes {p.name} {(c.splitOn "\n").length - 1}\n{c}"
    | .error e => s!"no {p.name} {e}\n"

end Ahead
