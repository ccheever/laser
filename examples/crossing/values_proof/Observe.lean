-- Cross-check both projections on the same Rust data as test-region.
-- Evaluate the quoted caller itself, including its no-call paths.
namespace Observe
open Laser.Values

def parse (s : String) : Option (Array Word) := do
  if s == "[]" then return #[]
  guard (s.startsWith "[" && s.endsWith "]")
  let parts := ((s.drop 1).dropEnd 1).toString.splitOn ","
  return (← parts.mapM fun t => do
    let n ← t.toNat?
    guard (n < 2^64)
    return word n).toArray

def check (shape line : String) : Option Nat := do
  let (before,cut,status,after) ← match line.splitOn " " with
    | [b,k,"=>",s,a] => some (b,k,s,a)
    | [b,"=>",s,a] => some (b,"0",s,a)
    | _ => none
  let xs ← parse before
  let ys ← parse after
  let k ← cut.toNat?
  guard (k < 2^64)
  let route := Direct.caller xs.size (fun i => if i = 1 then word k else 0)
  let .enter vs := route | do
    let .stop r := route | none
    guard (shape != "checked" && k > xs.size && r.toNat == (← status.toNat?) && xs == ys)
    return 0
  guard (k ≤ xs.size)
  let a := Caller.args ⟨0,xs.size,0⟩ vs
  let mem : Heap := ⟨fun p => xs[p/8]?.getD 0,[]⟩
  let (some (result,writes),some actual) := Refute.both Direct.trial a mem (fun _ => ~~~0)
    | none
  guard ((result,writes) == actual && result.toNat == (← status.toNat?))
  let mut out := xs
  for (p,w) in writes.reverse do
    guard (p % 8 == 0 && p/8 < out.size)
    out := out.set! (p/8) w
  guard (out == ys)
  return 1

end Observe

def main (args : List String) : IO Unit := do
  let [shape] := args | throw (IO.userError "expected one caller")
  let input ← IO.FS.lines "oracle.cases"
  let mut count := 0
  for line in input do
    let some n := Observe.check shape line | throw (IO.userError s!"mismatch at {line}")
    count := count+n
  IO.println s!"{count}/{input.size}"
