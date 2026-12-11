-- CLI entrypoint for `laser-lean-check` (`LLP 0018.000 §1.3`, `LLP 0019.000 §1.1`):
--   laser-lean-check <file.lsrw>                                       -> prints JSON CheckMask (exit 0)
--   laser-lean-check <file.lsrw> --emit-kernel <o.lean>                -> emits exact `by decide` Lean replay file
--   laser-lean-check <file.lsrw> --eval <fnId> <arg0> ...              -> executes `Semantics.lean` (defaultOracle)
--   laser-lean-check <file.lsrw> --eval-trace <trace> <fnId> <args...> -> executes `Semantics.lean` replaying Pilot trace!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — Main.lean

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

/-- Parse a Pilot trace file (`I <int>` / `B 0|1` per line) into an `Oracle` indexed by `step`! -/
def parseTraceOracle (content : String) : Oracle :=
  let lines := content.splitOn "\n"
  let entries : Array (Int × Bool) := lines.foldl (fun acc line =>
    let t := line.trimAscii.toString
    if t.startsWith "I " then
      let v := (t.drop 2).toString.toInt?.getD 0
      acc.push (v, false)
    else if t.startsWith "B " then
      let b := (t.drop 2).toString == "1" || (t.drop 2).toString == "true"
      acc.push (0, b)
    else acc) #[]
  { nextInt := fun step _ => (entries.getD step (0, false)).1
  , nextBool := fun step => (entries.getD step (0, false)).2
  , step := 0 }

def runEval (mod : ModIr) (oracle : Oracle) (fnId : Nat) (argStrs : List String) : IO UInt32 := do
  match mod.functions.find? (fun f => f.id == fnId) with
  | none =>
      IO.eprintln s!"laser-lean-check: unknown fnId {fnId}"
      return 2
  | some fn =>
      let vals := argStrs.filterMap String.toInt?
      let env0 : Env := bindCalleeParams fn.params vals (fun _ => 0)
      let lpOk := lenParamsOk env0 fn.lenParams
      let reqOk := fn.requires.all (fun r => decide (evalTerms env0 r.terms ≤ r.rhs))
      if !(lpOk && reqOk) then
        IO.println "TRAP contract"
        return 0
      match evalStmts mod.functions 100000 oracle env0 fn.body with
      | .ret (some rv) _ _ => IO.println s!"OK {rv}"; return 0
      | .ret none _ _ | .next _ _ => IO.println "OK 0"; return 0
      | .trap _ .bounds => IO.println "TRAP bounds"; return 0
      | .trap _ .overflow => IO.println "TRAP overflow"; return 0
      | .trap _ .divZero => IO.println "TRAP divzero"; return 0
      | .trap _ .contract => IO.println "TRAP contract"; return 0
      | .trap _ .fuel => IO.println "TRAP fuel"; return 0
      | .brk _ _ | .cont _ _ => IO.println "OK 0"; return 0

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
  | path :: "--eval-trace" :: tracePath :: fnIdStr :: argStrs =>
      let content ← IO.FS.readFile path
      let traceText ← IO.FS.readFile tracePath
      let oracle := parseTraceOracle traceText
      match parseLsrw content, fnIdStr.toNat? with
      | some (mod, _), some fnId => runEval mod oracle fnId argStrs
      | _, _ =>
          IO.eprintln "laser-lean-check: invalid --eval-trace arguments"
          return 2
  | path :: "--eval" :: fnIdStr :: argStrs =>
      let content ← IO.FS.readFile path
      match parseLsrw content, fnIdStr.toNat? with
      | some (mod, _), some fnId => runEval mod defaultOracle fnId argStrs
      | _, _ =>
          IO.eprintln "laser-lean-check: invalid --eval arguments"
          return 2
  | _ =>
      IO.eprintln "usage: laser-lean-check <file.lsrw> [--emit-kernel <out.lean> | --eval <fnId> <args...> | --eval-trace <trace> <fnId> <args...>]"
      return 2
