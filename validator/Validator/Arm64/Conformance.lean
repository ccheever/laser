import Validator.Arm64.ConformanceCoverage
import Validator.Arm64.Json
import Lean.Data.Json

open Lean Validator Validator.Arm64 Validator.Arm64.Conformance

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] compare the entire observed state, count every failure, and require every decoder form.
private structure Case where
  form : String
  word : BitVec 32
  code : Addr
  scratch : Addr
  literal : Addr
  literalBytes : Array Byte
  before : State
  after : State
  preMemory : Array Byte
  postMemory : Array Byte
  source : String
  seed : String
  index : Nat

private def bytes (j : Json) : Except String (Array Byte) := do
  let s ← j.getStr?
  if !s.startsWith "0x" then throw "expected byte string with 0x prefix"
  let chars := (s.toList.drop 2).toArray
  if chars.size % 2 != 0 then throw "odd byte string length"
  let mut out := #[]
  for i in [:chars.size/2] do
    let pair := String.ofList [chars[2*i]!, chars[2*i+1]!]
    out := out.push (← parseHex 8 (toJson ("0x" ++ pair)))
  return out

private def parseCase (j : Json) : Except String Case := do
  let f ← (← j.getObjVal? "form").getStr?
  let w ← parseHex 32 (← j.getObjVal? "word")
  let code ← parseHex 64 (← j.getObjVal? "code_address")
  let scratch ← parseHex 64 (← j.getObjVal? "scratch_base")
  let literal ← parseHex 64 (← j.getObjVal? "literal_base")
  let lb ← bytes (← j.getObjVal? "literal_memory")
  let pre ← State.fromJson (← j.getObjVal? "pre")
  let post ← State.fromJson (← j.getObjVal? "post")
  let pm ← bytes (← j.getObjVal? "pre_memory")
  let qm ← bytes (← j.getObjVal? "post_memory")
  let source ← (← j.getObjVal? "source").getStr?
  let seed ← (← j.getObjVal? "seed").getStr?
  let index ← (← j.getObjVal? "case").getNat?
  if pre.pc != code then throw "pre.pc differs from code_address"
  if pm.size != 2048 || qm.size != 2048 then throw "expected complete 2048-byte scratch snapshots"
  if lb.size != 0 && lb.size != 16 then throw "expected zero or 16 literal bytes"
  if code.toNat % 4 != 0 then throw "unaligned code address"
  let inScratch := fun a => (a - scratch).toNat < 2048
  if (List.range 4).any (fun i => inScratch (code + BitVec.ofNat 64 i)) then
    throw "code and scratch overlap"
  if lb.size != 0 && (List.range 16).any (fun i =>
      inScratch (literal + BitVec.ofNat 64 i) ||
      (literal + BitVec.ofNat 64 i - code).toNat < 4) then
    throw "literal overlaps scratch or instruction"
  match decodeWithForm w with
  | none => throw s!"word {hex w} is undecodable"
  | some (name, _) => if name != f then throw s!"form label {f} differs from decoded form {name}"
  let memory : Mem := fun a =>
    if (a-code).toNat < 4 then w.extractLsb' ((a-code).toNat*8) 8
    else if (a-scratch).toNat < pm.size then pm[(a-scratch).toNat]!
    else if (a-literal).toNat < lb.size then lb[(a-literal).toNat]!
    else 0
  return ⟨f, w, code, scratch, literal, lb, { pre with mem := memory }, post, pm, qm, source, seed, index⟩

private def differences (c : Case) : List String := Id.run do
  let some got := step c.before | return ["step refused instruction"]
  let mut diffs := []
  let some instr := decode c.word | return ["decoder refused instruction"]
  if !writesInScratch instr c.before c.scratch then
    diffs := ["memory frame: model store footprint escapes scratch (all outside addresses must be unchanged)"]
  for i in List.finRange 31 do
    if got.x i != c.after.x i then
      diffs := diffs ++ [s!"X{i.val}: model={hex (got.x i)} hardware={hex (c.after.x i)}"]
  for i in List.finRange 32 do
    if got.v i != c.after.v i then
      diffs := diffs ++ [s!"V{i.val}: model={hex (got.v i)} hardware={hex (c.after.v i)}"]
  if got.sp != c.after.sp then diffs := diffs ++ [s!"SP: model={hex got.sp} hardware={hex c.after.sp}"]
  if got.pc != c.after.pc then diffs := diffs ++ [s!"PC: model={hex got.pc} hardware={hex c.after.pc}"]
  if got.flags != c.after.flags then
    diffs := diffs ++ [s!"NZCV: model={repr got.flags} hardware={repr c.after.flags}"]
  for i in [:c.postMemory.size] do
    let a := c.scratch + BitVec.ofNat 64 i
    if got.mem a != c.postMemory[i]! then
      diffs := diffs ++ [s!"memory+{i}: model={hex (got.mem a)} hardware={hex c.postMemory[i]!}"]
  return diffs

private structure Counts where
  cases : Nat := 0
  passes : Nat := 0
  failures : Nat := 0
  shown : Nat := 0
  coverage : Coverage := {}
  deriving Inhabited

private def templates : IO UInt32 := do
  for f in forms do
    IO.println s!"{f.name}\t{f.family}\t{hex f.mask}\t{hex f.bits}\t{String.intercalate ";" ((fields f).map Field.template)}"
  return 0

private def checkFile (path : System.FilePath) (allowReplay := false) : IO UInt32 := do
  let stream ← IO.FS.Handle.mk path .read
  let inventory := forms.toArray
  let mut counts := inventory.map (fun _ => ({} : Counts))
  let mut lineNo := 0
  let mut errors := 0
  let mut replay := 0
  repeat
    let line ← stream.getLine
    if line.isEmpty then break
    lineNo := lineNo + 1
    let parsed := Json.parse line >>= parseCase
    match parsed with
    | .error error =>
      errors := errors + 1
      IO.eprintln s!"line {lineNo}: invalid record: {error}"
    | .ok c =>
      let some idx := inventory.findIdx? (fun f => f.name == c.form) | do
        errors := errors + 1
        IO.eprintln s!"line {lineNo}: unknown form {c.form}"
        continue
      let mut diffs := differences c
      if c.source != "hardware" then
        replay := replay + 1
        if !allowReplay then diffs := s!"source={c.source}; hardware evidence required" :: diffs
      let old := counts[idx]!
      let failed := !diffs.isEmpty
      if failed && old.shown < 3 then
        IO.eprintln s!"FAIL line={lineNo} form={c.form} seed={c.seed} case={c.index} word={hex c.word} pc={hex c.code}:"
        for diff in diffs.take 12 do IO.eprintln s!"  {diff}"
        if diffs.length > 12 then IO.eprintln s!"  ... {diffs.length-12} additional differences"
      counts := counts.set! idx ⟨old.cases+1, old.passes+(if failed then 0 else 1),
        old.failures+(if failed then 1 else 0), old.shown+(if failed then 1 else 0),
        old.coverage.add inventory[idx]! c.word c.before c.after⟩
  let mut cases := 0
  let mut passes := 0
  let mut failures := 0
  let mut missing := 0
  let mut coverageFailures := 0
  for i in [:inventory.size] do
    let n := counts[i]!
    cases := cases+n.cases; passes := passes+n.passes; failures := failures+n.failures
    if n.cases == 0 then missing := missing+1
    let gaps := n.coverage.missing inventory[i]! n.cases
    if !gaps.isEmpty then
      coverageFailures := coverageFailures+1
      IO.eprintln s!"COVERAGE {inventory[i]!.name}: missing {String.intercalate "," gaps}"
    IO.println s!"{inventory[i]!.name}: cases={n.cases} passes={n.passes} failures={n.failures} coverage={if gaps.isEmpty then "pass" else "FAIL"} {n.coverage.report inventory[i]!}"
  IO.println s!"TOTAL forms={inventory.size} covered={inventory.size-missing} cases={cases} passes={passes} failures={failures} invalid={errors} missing={missing} coverage_failures={coverageFailures} replay={replay}"
  if replay > 0 then IO.println "REPLAY: synthetic records are checker tests, not hardware conformance."
  return if failures+errors+missing+coverageFailures == 0 then 0 else 1

/-- [inferred] Explicit replay mode supplies a test oracle for the JSON/checker plumbing only. -/
private def makeReplay (path : System.FilePath) : IO UInt32 := do
  let input ← IO.FS.Handle.mk path .read
  repeat
    let line ← input.getLine
    if line.isEmpty then break
    let j ← match Json.parse line with
      | .ok j => pure j | .error e => throw (IO.userError e)
    let c ← match parseCase j with
      | .ok c => pure c | .error e => throw (IO.userError e)
    let some post := step c.before | throw (IO.userError "replay step refused")
    let memory := "0x" ++ String.join ((List.range 2048).map fun i =>
      (hex (post.mem (c.scratch + BitVec.ofNat 64 i))).drop 2 |>.toString)
    let fields ← match j.getObj? with
      | .ok o => pure o.toArray | .error e => throw (IO.userError e)
    let replaced := fields.map fun (k,v) =>
      (k, if k == "post" then post.toJson else if k == "post_memory" then toJson memory
        else if k == "source" then toJson "model-replay" else v)
    IO.println (Json.mkObj replaced.toList).compress
  return 0

def main (args : List String) : IO UInt32 := do
  try
    match args with
    | ["--templates"] => templates
    | ["--make-replay", path] => makeReplay path
    | ["--allow-replay", path] => checkFile path true
    | [path] => checkFile path
    | _ => IO.eprintln "usage: conformance RESULTS.jsonl | --templates | --make-replay FILE | --allow-replay FILE"; return 2
  catch e =>
    IO.eprintln s!"conformance: {e}"
    return 2
