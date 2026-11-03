import Lean.Replay

-- [observed] Counts structural Expr occurrences without normalization.
open Lean

private partial def stats (e : Expr) : Nat × Nat × Nat × Nat :=
  let plus (a b : Nat × Nat × Nat × Nat) :=
    (a.1+b.1,a.2.1+b.2.1,a.2.2.1+b.2.2.1,a.2.2.2+b.2.2.2)
  let children := match e with
    | .app f a => plus (stats f) (stats a)
    | .lam _ t b _ | .forallE _ t b _ => plus (stats t) (stats b)
    | .letE _ t v b _ => plus (stats t) (plus (stats v) (stats b))
    | .mdata _ v | .proj _ _ v => stats v
    | _ => (0,0,0,0)
  let self := match e with
    | .lit (.natVal _) => (1,1,0,0)
    | .lit (.strVal s) => (1,0,1,s.length)
    | _ => (1,0,0,0)
  plus self children

unsafe def main (args : List String) : IO Unit := do
  let target :: names := args | throw <| IO.userError "TARGET NAMES..."
  initSearchPath (← findSysroot)
  Lean.withImportModules #[{module := target.toName}] {} fun env => do
    for name in names do
      let some ci := env.find? name.toName | throw <| IO.userError s!"unknown {name}"
      if let some value := ci.value? (allowOpaque := true) then
        let (nodes,nats,strings,chars) := stats value
        IO.println s!"{name}\tnodes={nodes}\tnat-literals={nats}\tstring-literals={strings}\tchars={chars}"
