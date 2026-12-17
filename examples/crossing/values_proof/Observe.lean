-- Cross-check both projections on the same Rust data as test-region.
-- Entry formation is explicit here. Invalid cuts never enter the body.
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
  if k > xs.size then
    guard (shape != "checked" && status == "2" && xs == ys)
    return 0
  let n := min k (xs.size-k)
  let a : Args := if shape == "checked" then fun _ => ⟨0,xs.size,0⟩ else fun i =>
    if i == 0 then ⟨0,if shape == "clipped" then n else k,0⟩
    else ⟨8*k,if shape == "clipped" then n else xs.size-k,0⟩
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
