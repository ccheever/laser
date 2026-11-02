/-
Usage, inside a built package:
  LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ../../_orch/lean-guard.py \
    ../raw/cc0/inspect.log /usr/bin/time -l lake env lean --run \
    ../showcase/checking/InspectTerms.lean TARGET DECLARATION ...
Inspects stored terms only. Prints a shallow syntax sketch and all referenced
constant names, without normalizing the proof or constructing any proof.
-/
import Lean.Replay
open Lean

private partial def sketch (e : Expr) (depth : Nat) : String :=
  if depth == 0 then "…" else
  match e with
  | .const n _ => s!"{n}"
  | .app f a => s!"({sketch f (depth-1)} {sketch a (depth-1)})"
  | .lam n t b _ => s!"(fun {n} : {sketch t (depth-1)} => {sketch b (depth-1)})"
  | .forallE n t b _ => s!"(forall {n} : {sketch t (depth-1)}, {sketch b (depth-1)})"
  | .letE n _ v b _ => s!"(let {n} := {sketch v (depth-1)}; {sketch b (depth-1)})"
  | .bvar i => s!"#{i}"
  | .fvar v => s!"fvar:{v.name}"
  | .mvar v => s!"mvar:{v.name}"
  | .sort l => s!"Sort {l}"
  | .lit (.natVal n) => if n < 1000000000 then s!"{n}" else "large-nat-literal"
  | .lit (.strVal s) => s!"string({s.length} chars)"
  | .mdata _ e => sketch e depth
  | .proj n i e => s!"{n}.{i}({sketch e (depth-1)})"

unsafe def main (args : List String) : IO UInt32 := do
  let target :: names := args | throw <| IO.userError "expected TARGET DECLARATIONS..."
  initSearchPath (← findSysroot)
  Lean.withImportModules #[{ module := target.toName }] {} fun env => do
    for name in names do
      let some ci := env.find? name.toName | throw <| IO.userError s!"unknown {name}"
      IO.println s!"DECLARATION {name}"
      IO.println s!"TYPE {sketch ci.type 8}"
      if let some value := ci.value? (allowOpaque := true) then
        IO.println s!"VALUE {sketch value 8}"
        IO.println "REFERENCES"
        for n in (value.getUsedConstants.toList.mergeSort (fun a b => a.toString ≤ b.toString)) do
          IO.println n
  return 0
