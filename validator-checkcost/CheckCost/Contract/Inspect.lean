import Lean

/-! [observed] Read stored terms without normalizing or adding any theorem. -/
open Lean

private def children : Expr → List Expr
  | .app f a => [f, a]
  | .lam _ t b _ | .forallE _ t b _ => [t, b]
  | .letE _ t v b _ => [t, v, b]
  | .mdata _ e | .proj _ _ e => [e]
  | _ => []

private partial def distinctNodes (todo : List Expr) (seen : Std.HashSet Expr := {}) : Nat :=
  match todo with
  | [] => seen.size
  | e :: rest =>
    if seen.contains e then distinctNodes rest seen
    else distinctNodes (children e ++ rest) (seen.insert e)

unsafe def main (args : List String) : IO UInt32 := do
  let [output] := args | throw <| IO.userError "expected OUTPUT.tsv"
  initSearchPath (← findSysroot)
  let out ← IO.FS.Handle.mk output .write
  Lean.withImportModules #[{module := `CheckCost.Contract.Audit}] {} fun env => do
    out.putStrLn "name\tmodule\tkind\ttype_distinct_nodes\tvalue_distinct_nodes\tused_constants\treplayed"
    for (n, ci) in env.constants.map₁.toList do
      let moduleName := match env.getModuleIdxFor? n with
        | some idx => env.header.moduleNames[idx.toNat]!
        | none => .anonymous
      if Name.isPrefixOf `CheckCost.Contract moduleName then
        let kind := match ci with
          | .thmInfo _ => "theorem"
          | _ => "other"
        let nodes := ci.value? (allowOpaque := true) |>.map (fun e => distinctNodes [e]) |>.getD 0
        out.putStrLn s!"{n}\t{moduleName}\t{kind}\t{distinctNodes [ci.type]}\t{nodes}\t{ci.getUsedConstantsAsSet.size}\t{!ci.isUnsafe && !ci.isPartial}"
    out.flush
  return 0
