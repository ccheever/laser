import Program
import Validator.Showcase.FragmentV1Check
open Validator.Showcase.FragmentV1
open LaserFragment
-- [observed] IO data only; no theorem or compiled proof oracle.
partial def walks (p : Program) (fuel : Nat) (name : String) : Nat × Nat :=
  match fuel with
  | 0 => (0, 0)
  | fuel+1 => match p.function name with
    | .error _ => (0, 0)
    | .ok fn => (calls fn.body).foldl (fun (nodes, leaves) callee =>
        let (n, l) := walks p fuel callee
        (nodes+n, leaves+l)) (1, if (calls fn.body).isEmpty then 1 else 0)
def main : IO Unit := do
  for fn in program.functions do
    let (nodes, leaves) := walks program 19 fn.name
    if let .ok frame := staticFrame program fn then
      IO.FS.writeFile s!"../raw/ck1z/frame-{fn.name}.txt" (reprStr frame)
    IO.println s!"{fn.name}\t{nodes}\t{leaves}\t{(calls fn.body).length}\t{repr (calls fn.body)}"
