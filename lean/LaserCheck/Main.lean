-- CLI entrypoint for `laser-lean-check` (`LLP 0018.000 §1.3`, `LLP 0019.000 §1.1`, `LLP 0020.000 §1.3`):
--   laser-lean-check <file.lsrw>                                       -> prints JSON CheckMask (exit 0)
--   laser-lean-check --check-batch <file.lsrw> ...                    -> exact inputs each followed by a JSON CheckMask
--   laser-lean-check <file.lsrw> --emit-kernel <o.lean>                -> emits exact `by decide` Lean replay file
--   laser-lean-check <file.lsrw> --eval <fnId> <arg0> ...              -> executes `Semantics.lean` (defaultOracle)
--   laser-lean-check <file.lsrw> --eval-trace <trace> <fnId> <args...> -> executes `Semantics.lean` replaying Pilot trace!
--   laser-lean-check <file.lsrw> --eval-trace-batch <batch.txt>        -> executes many (fnId, tracePath, args...) lines in one process!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — Main.lean
-- @ref LLP 0020.000#13-step-61--dual-oracle-edge-2-tcb-fuzzer-deletion-soundness--batch-4th-arm-trace-replay — --eval-trace-batch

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

/-- Parse a Pilot trace file (`I <int>` / `B 0|1` per line) into `(Oracle, expectedSteps)`! -/
def parseTraceOracleWithLen (content : String) : Oracle × Nat :=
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
  let o : Oracle :=
    { nextInt := fun step _ => (entries.getD step (0, false)).1
    , nextBool := fun step => (entries.getD step (0, false)).2
    , step := 0 }
  (o, entries.size)

def formatTrapKind : TrapKind → String
  | .bounds => "bounds"
  | .overflow => "overflow"
  | .divZero => "divzero"
  | .contract => "contract"
  | .fuel => "fuel"

def formatSiteOpt : Option SiteId → String
  | some s => toString s
  | none => "none"

/-- Evaluate one function call against `Semantics.lean`.
    When `expectedSteps? = some n`, enforces `o'.step == n` on EVERY non-trapping exit
    (returning `TRACE_DESYNC <step> <expected>` on mismatch!) and prints `TRAP <kind> <siteId|none>`. -/
def evalOneToString (mod : ModIr) (oracle : Oracle) (expectedSteps? : Option Nat)
    (fnId : Nat) (argStrs : List String) (withSiteId : Bool) : String :=
  match mod.functions.find? (fun f => f.id == fnId) with
  | none => s!"ERR unknown_fnId {fnId}"
  | some fn =>
      let vals := argStrs.filterMap String.toInt?
      let env0 : Env := bindCalleeParams fn.params vals (fun _ => 0)
      let lpOk := lenParamsOk env0 fn.lenParams
      let reqOk := fn.requires.all (fun r => decide (evalTerms env0 r.terms ≤ r.rhs))
      if !(lpOk && reqOk) then
        if withSiteId then "TRAP contract none" else "TRAP contract"
      else
        let checkTrace (o' : Oracle) (okMsg : String) : String :=
          match expectedSteps? with
          | some exp =>
              if o'.step == exp then okMsg
              else s!"TRACE_DESYNC {o'.step} {exp}"
          | none => okMsg
        match evalStmts mod.functions 100000 oracle env0 fn.body with
        | .ret (some rv) o' _ => checkTrace o' s!"OK {rv}"
        | .ret none o' _ | .next o' _ | .brk o' _ | .cont o' _ => checkTrace o' "OK 0"
        | .trap site k =>
            if withSiteId then s!"TRAP {formatTrapKind k} {formatSiteOpt site}"
            else s!"TRAP {formatTrapKind k}"

def runEval (mod : ModIr) (oracle : Oracle) (expectedSteps? : Option Nat)
    (fnId : Nat) (argStrs : List String) (withSiteId : Bool) : IO UInt32 := do
  let res := evalOneToString mod oracle expectedSteps? fnId argStrs withSiteId
  if res.startsWith "ERR " then
    IO.eprintln s!"laser-lean-check: {res}"
    return 2
  IO.println res
  return 0

def main (args : List String) : IO UInt32 := do
  match args with
  -- @ref LLP 0034.004#bounded-replay — bind each mask to the exact string parsed here.
  | "--check-batch" :: first :: rest =>
      for path in first :: rest do
        let content ← IO.FS.readFile path
        match parseLsrw content with
        | none =>
            IO.eprintln s!"laser-lean-check: failed to parse .lsrw file `{path}`"
            return 2
        | some (mod, wit) =>
            IO.println content
            IO.println (formatMaskJson (checkModuleMask mod wit))
      return 0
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
  | [path, "--eval-trace-batch", batchPath] =>
      let content ← IO.FS.readFile path
      let batchText ← IO.FS.readFile batchPath
      match parseLsrw content with
      | none =>
          IO.eprintln s!"laser-lean-check: failed to parse .lsrw file `{path}`"
          return 2
      | some (mod, _) =>
          for line in batchText.splitOn "\n" do
            let t := line.trimAscii.toString
            if t.isEmpty then continue
            let toks := (t.splitOn " ").filter (fun s => !s.isEmpty)
            match toks with
            | fnIdStr :: tracePath :: argStrs =>
                match fnIdStr.toNat? with
                | some fnId =>
                    let traceText ← IO.FS.readFile tracePath
                    let (oracle, expSteps) := parseTraceOracleWithLen traceText
                    IO.println (evalOneToString mod oracle (some expSteps) fnId argStrs true)
                | none =>
                    IO.println s!"ERR bad_fnId {fnIdStr}"
            | _ =>
                IO.println s!"ERR bad_batch_line {t}"
          return 0
  | path :: "--eval-trace" :: tracePath :: fnIdStr :: argStrs =>
      let content ← IO.FS.readFile path
      let traceText ← IO.FS.readFile tracePath
      let (oracle, _) := parseTraceOracleWithLen traceText
      match parseLsrw content, fnIdStr.toNat? with
      | some (mod, _), some fnId => runEval mod oracle none fnId argStrs false
      | _, _ =>
          IO.eprintln "laser-lean-check: invalid --eval-trace arguments"
          return 2
  | path :: "--eval" :: fnIdStr :: argStrs =>
      let content ← IO.FS.readFile path
      match parseLsrw content, fnIdStr.toNat? with
      | some (mod, _), some fnId => runEval mod defaultOracle none fnId argStrs false
      | _, _ =>
          IO.eprintln "laser-lean-check: invalid --eval arguments"
          return 2
  | _ =>
      IO.eprintln "usage: laser-lean-check --check-batch <files...> | laser-lean-check <file.lsrw> [--emit-kernel <out.lean> | --eval <fnId> <args...> | --eval-trace <trace> <fnId> <args...> | --eval-trace-batch <batch.txt>]"
      return 2
