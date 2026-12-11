-- CLI entrypoint for `laser-lean-check` (`LLP 0018.000 §1.3`):
--   laser-lean-check <file.lsrw>                       -> prints JSON CheckMask (exit 0)
--   laser-lean-check <file.lsrw> --emit-kernel <o.lean> -> emits exact `by decide` Lean replay file
--   laser-lean-check <file.lsrw> --eval <fnId> <arg0> ... -> executes `Semantics.lean` (4th arm!)
--
-- @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — Main.lean

import LaserCheck

open LaserCheck

def formatNatList (xs : List Nat) : String :=
  "[" ++ String.intercalate "," (xs.map toString) ++ "]"

def formatMaskJson (m : CheckMask) : String :=
  let items := m.fnMasks.map (fun fm =>
    "{\"fn_id\":" ++ toString fm.fnId ++
    ",\"cutpoints_ok\":" ++ (if fm.cutpointsOk then "true" else "false") ++
    ",\"approved_sites\":" ++ formatNatList fm.approvedSites ++
    ",\"certified_ens\":" ++ formatNatList fm.certifiedEns ++ "}")
  "{\"fn_masks\":[" ++ String.intercalate "," items ++ "]}"

def main (args : List String) : IO UInt32 := do
  match args with
  | [path] =>
      let content ← IO.FS.readFile path
      match parseLsrw content with
      | none =>
          IO.eprintln s!"laser-lean-check: failed to parse .lsrw file `{path}`"
          return 2
      | some (mod, wit) =>
          let mask := checkModuleMask mod wit
          IO.println (formatMaskJson mask)
          return 0
  | [path, "--emit-kernel", outPath] =>
      let content ← IO.FS.readFile path
      match parseLsrw content with
      | none =>
          IO.eprintln s!"laser-lean-check: failed to parse .lsrw file `{path}`"
          return 2
      | some (mod, wit) =>
          let mask := checkModuleMask mod wit
          IO.FS.writeFile outPath (emitKernelReplayLean mod wit mask)
          IO.println (formatMaskJson mask)
          return 0
  | path :: "--eval" :: fnIdStr :: argStrs =>
      let content ← IO.FS.readFile path
      match parseLsrw content, fnIdStr.toNat? with
      | some (mod, _), some fnId =>
          match mod.functions.find? (fun f => f.id == fnId) with
          | none =>
              IO.eprintln s!"laser-lean-check: unknown fnId {fnId}"
              return 2
          | some fn =>
              let vals := argStrs.filterMap String.toInt?
              let allVars := fn.params.map Prod.fst ++ fn.lenParams.map Prod.fst
              let env0 : Env := (allVars.zip vals).foldl (fun e (v, val) => envUpdate e v val) (fun _ => 0)
              let reqOk := fn.requires.all (fun r => decide (evalTerms env0 r.terms ≤ r.rhs))
              if !reqOk then
                IO.println "TRAP contract"
                return 0
              match evalStmts mod.functions 100000 env0 fn.body with
              | .ret (some rv) _ => IO.println s!"OK {rv}"; return 0
              | .ret none _ | .next _ => IO.println "OK 0"; return 0
              | .trap _ .bounds => IO.println "TRAP bounds"; return 0
              | .trap _ .overflow => IO.println "TRAP overflow"; return 0
              | .trap _ .divZero => IO.println "TRAP divzero"; return 0
              | .trap _ .contract => IO.println "TRAP contract"; return 0
              | .trap _ .fuel => IO.println "TRAP fuel"; return 0
              | .brk _ | .cont _ => IO.println "OK 0"; return 0
      | _, _ =>
          IO.eprintln "laser-lean-check: invalid --eval arguments"
          return 2
  | _ =>
      IO.eprintln "usage: laser-lean-check <file.lsrw> [--emit-kernel <out.lean> | --eval <fnId> <args...>]"
      return 2
