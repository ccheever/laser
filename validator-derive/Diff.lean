import Derive

/-!
[inferred] Differential: the serial reference against the block model (and
its fast-path variant) on a file corpus, the existing JSON harness's generated
families (`showcase/json/harness/src/differential.rs`, same seed and
generator), and block-boundary edge cases. Then samples of every per-kernel
obligation, which are executable predicates. Usage:
`lake exe derive-diff [--list FILE] [--words FILE]`, where FILE lists one
path per line; `--words` reads `name<TAB>hex-input<TAB>result` lines written
by `words-index` and compares them with the reference.
-/
open Derive.Json

def bytesOf (s : String) : List Byte := s.toUTF8.toList.map (·.toBitVec)
def rawBytes (xs : List Nat) : List Byte := xs.map (BitVec.ofNat 8)
def rep (n : Nat) (s : String) : List Byte := (List.replicate n (bytesOf s)).flatten

structure Tally where
  cases : Nat := 0
  accepted : Nat := 0
  failures : Array String := #[]
  families : Array (String × Nat) := #[]
  wordsUtf8 : Nat := 0
  wordsUtf8Bad : Nat := 0
  wordsOther : Nat := 0
  wordsOtherBad : Nat := 0
  wordsFF : Nat := 0
  wordsShown : Array String := #[]

def hex (xs : List Byte) : String :=
  let d := "0123456789abcdef".toList
  String.join (xs.map fun b => String.ofList [d[b.toNat / 16]!, d[b.toNat % 16]!])

def toBytes (xs : List Byte) : ByteArray := ⟨(xs.map (·.toNat.toUInt8)).toArray⟩

def parseWords (line : String) : Option (List Nat) :=
  let line := (line.splitOn "\n").headD ""
  if line == "-" then none else some ((line.splitOn ",").map String.toNat!)

/-- One case: reference against the block model and its fast-path variant,
and, when given a line of `words-index` output, against the stage-1 words,
split by whether the input is valid UTF-8 (the only inputs the index-only
words are called on) and whether it contains 0xFF. -/
def Tally.case (t : Tally) (label : String) (input : List Byte) (words : Option String) : Tally :=
  let r := reference input
  let b := Block.blockModel input
  let f := Block.blockModelFast input
  let t := { t with cases := t.cases + 1, accepted := t.accepted + (if r.isSome then 1 else 0) }
  let t := if r != b || r != f then
      { t with failures := t.failures.push s!"{label}: len {input.length} ref {repr r} block {repr b} fast {repr f} input {hex (input.take 200)}" }
    else t
  match words with
  | none => t
  | some l =>
    let w := parseWords l
    let agree := r == w
    let t := if agree || t.wordsShown.size ≥ 5 then t else
      { t with wordsShown := t.wordsShown.push s!"words: ref {repr r} words {repr w} input {hex (input.take 80)}" }
    if (toBytes input).validateUTF8 then
      { t with wordsUtf8 := t.wordsUtf8 + 1, wordsUtf8Bad := t.wordsUtf8Bad + (if agree then 0 else 1) }
    else
      { t with wordsOther := t.wordsOther + 1, wordsOtherBad := t.wordsOtherBad + (if agree then 0 else 1),
               wordsFF := t.wordsFF + (if !agree && input.contains 0xFF then 1 else 0) }

/-- The harness's LCG (`random` in differential.rs). -/
def lcg (s : UInt64) : UInt64 := s * 6364136223846793005 + 1442695040888963407

def directed : List (List Byte) :=
  (["null", "true", "0", "-0", "1.0", "{\"x\":1,\"x\":2}", "[\"\\u0000\",\"\\udbff\\udfff\"]",
    "", " ", "01", "+1", "1.", ".1", "1e", "falsy", "[1,]", "{\"x\":}", "{}{}",
    "\"\\ud800\"", "\"\\udfff\"", "18446744073709551615", "18446744073709551616",
    "-9223372036854775808", "-9223372036854775809", "1.7976931348623157e308",
    "1.7976931348623159e308", "1e-99999999999999999999999999",
    "0e99999999999999999999999999999", "1e99999999999999999999999999999",
    "4.9406564584124654e-324", "2.4703282292062327e-324", "-0.0", "-0e0",
    "18446744073709551616.0", "9223372036854775808.0",
    "1.00000000000000011102230246251565404236316680908203125"].map bytesOf)
  ++ [rawBytes [0xef, 0xbb, 0xbf, 0x7b, 0x7d]]
  ++ ([1, 2, 31, 32, 127, 255, 1022, 1023, 1024, 1025, 2048].map fun d =>
        rep d "[" ++ bytesOf "0" ++ rep d "]")
  ++ [bytesOf "0." ++ rep 999999 "0" ++ bytesOf "1e1000000"]
  ++ ([[0xc0, 0xaf], [0xed, 0xa0, 0x80], [0xf4, 0x90, 0x80, 0x80], [0xff], [0x80]].flatMap fun bad =>
      [0, 1, 14, 15, 16, 31, 63, 64, 65].map fun off =>
        bytesOf "\"" ++ rep off "a" ++ rawBytes bad ++ bytesOf "\"")

def fixtures : List (List Byte) :=
  ["{\"a\":[1,true,null,\"x\\u1234\"]}", "[\"\\ud83d\\ude03\",-1.25e-9]"].map bytesOf

def truncations : List (List Byte) :=
  fixtures.flatMap fun f => (List.range f.length).map f.take

def substitutions : List (List Byte) :=
  fixtures.flatMap fun f =>
    (List.range f.length).flatMap fun p => (List.range 256).map fun v => f.set p (BitVec.ofNat 8 v)

/-- random-bytes, random-number and generated-structured, in the harness's order. -/
def harnessRandom : List (List Byte) × List (List Byte) × List (List Byte) := Id.run do
  let mut s : UInt64 := 0x123456789abcdef0
  let mut rb := #[]; let mut rn := #[]; let mut st := #[]
  for i in [0:3000] do
    s := lcg s
    let n := (s % 128).toNat
    let mut bytes := #[]
    for _ in [0:n] do
      s := lcg s
      bytes := bytes.push (BitVec.ofNat 8 (s >>> 32).toNat)
    rb := rb.push bytes.toList
    s := lcg s; let a := s % 10000000
    s := lcg s; let b := s % 10000000
    s := lcg s; let e := s % 500
    let sign := if i % 2 == 0 then "-" else ""
    let esign := if i % 3 == 0 then "-" else ""
    rn := rn.push (bytesOf s!"{sign}{a}.{b}e{esign}{e}")
    if i < 1000 then
      s := lcg s; let x := s % 1000000
      s := lcg s; let y := s % 1000000
      st := st.push (bytesOf s!"\{\"a\":[{x},\"\\ud83d\\ude03\",true,null],\"a\":\{\"\\u0000\":{y}}}")
  return (rb.toList, rn.toList, st.toList)

/-- Block boundaries at every offset 0–130 for several shapes. -/
def offsets : List (List Byte) :=
  (List.range 131).flatMap fun k =>
    [ rep k " " ++ bytesOf "{\"k\":[1,\"x\\\"y\",null]}",
      bytesOf "\"" ++ rep k "a" ++ bytesOf "\"",
      bytesOf "[" ++ rep k "1" ++ bytesOf "]",
      rep k "a" ++ bytesOf "\"b\" c",
      rep k "\\" ++ bytesOf "\"x\"",
      rep k "x",
      rep k " " ]

/-- Backslash runs of length 1–9 ending at every position 50–140, inside and
outside a string, followed by a quote. -/
def backslashRuns : List (List Byte) :=
  (List.range 9).flatMap fun r0 => (List.range 91).flatMap fun p0 =>
    let r := r0 + 1; let p := p0 + 50
    [ bytesOf "\"" ++ rep (p - r - 1) "a" ++ rep r "\\" ++ bytesOf "\"z\"",
      rep (p - r) " " ++ rep r "\\" ++ bytesOf "\" [\"" ,
      rep (p - r) "a" ++ rep r "\\" ++ bytesOf "\"\\\\\" 1" ]

def quotes6364 : List (List Byte) :=
  [ rep 63 " " ++ bytesOf "\"ab\"", rep 64 " " ++ bytesOf "\"ab\"",
    rep 63 " " ++ bytesOf "\"\"", rep 62 " " ++ bytesOf "\"\"",
    bytesOf "\"" ++ rep 62 "a" ++ bytesOf "\"\"", bytesOf "\"" ++ rep 62 "a" ++ bytesOf "\" ",
    rep 63 "x" ++ bytesOf "\"y\"", rep 63 "x" ++ bytesOf "\\\"y",
    rep 62 "x" ++ bytesOf "\\\"\"", rep 127 " " ++ bytesOf "\"\"",
    bytesOf "[" ++ rep 62 " " ++ bytesOf "\"" ++ rep 64 "q" ++ bytesOf "\"]" ]

def multiples : List (List Byte) :=
  [64, 128, 192, 256].flatMap fun n =>
    [ rep n "1", rep (n / 2) "[" ++ rep (n / 2) "]", rep n " ", rep (n - 1) " " ++ bytesOf "1",
      bytesOf "\"" ++ rep (n - 2) "a" ++ bytesOf "\"", bytesOf "\"" ++ rep (n - 1) "a",
      rep (n / 4) "[1,]" ]

def unterminated : List (List Byte) :=
  [bytesOf "\"", bytesOf "\"abc", bytesOf "\"\\\"", bytesOf "[\"a\\\\\\\"]", bytesOf "\"\"\""]
  ++ ([61, 62, 63, 64, 65, 126, 127, 128].map fun k => bytesOf "\"" ++ rep k "a")

def controls : List (List Byte) :=
  (List.range 33).flatMap fun c => [60, 61, 62, 63, 64, 65, 66].flatMap fun p =>
    let ctl := rawBytes [c]
    [ bytesOf "\"" ++ rep (p - 1) "a" ++ ctl ++ bytesOf "\"",
      rep p " " ++ ctl ++ bytesOf "[1]",
      bytesOf "[" ++ rep (p - 1) "1" ++ ctl ++ bytesOf "]",
      bytesOf "\"" ++ rep (p - 2) "a" ++ bytesOf "\"" ++ ctl ++ bytesOf "\"b\"" ]

/-- Random lexical streams over the bytes that matter, lengths 0–299. -/
def lexical (count : Nat) : List (List Byte) := Id.run do
  let alphabet := rawBytes [0x22, 0x5c, 0x5b, 0x5d, 0x7b, 0x7d, 0x3a, 0x2c, 0x20, 0x0a, 0x09,
    0x0d, 0x61, 0x31, 0x01, 0x1f, 0xff, 0x80, 0x22, 0x5c, 0x5c, 0x20]
  let mut s : UInt64 := 0x0123456789abcdef
  let mut out := #[]
  for _ in [0:count] do
    s := lcg s
    let n := ((s >>> 33) % 300).toNat
    let mut bytes := #[]
    for _ in [0:n] do
      s := lcg s
      bytes := bytes.push alphabet[((s >>> 33) % alphabet.length.toUInt64).toNat]!
    out := out.push bytes.toList
  return out.toList

def fileCases (path : System.FilePath) : IO (List (List Byte)) := do
  let bytes := (← IO.FS.readBinFile path).toList.map (·.toBitVec)
  let n := bytes.length
  let flips := if n == 0 then [] else
    [(0, 0x80), (n / 2, 1), (n - 1, 0xff)].map fun (p, m) => bytes.set p (bytes[p]! ^^^ m)
  return bytes :: ([0, 1, n / 2, n - 1].map (bytes.take ·)) ++ flips

def readList (path : String) : IO (List String) := do
  return (← IO.FS.lines path).toList.filter (· ≠ "")

def report (t : Tally) (words : Bool) : IO Bool := do
  for (name, n) in t.families do IO.println s!"  {name}: {n}"
  IO.println s!"cases {t.cases}, accepted {t.accepted}, refused {t.cases - t.accepted}, disagreements {t.failures.size}"
  for f in t.failures.toList.take 20 do IO.eprintln f
  if words then
    for w in t.wordsShown do IO.eprintln w
    IO.println s!"reference vs stage1.s json_stage1_index: valid UTF-8 {t.wordsUtf8} cases, {t.wordsUtf8Bad} disagreements; other {t.wordsOther} cases, {t.wordsOtherBad} disagreements ({t.wordsFF} contain 0xFF)"
  return t.failures.isEmpty && t.wordsUtf8Bad == 0

open Derive.Json.Cert Derive.Json.Block in
/-- Executable checks of the obligations: exhaustive where the domain is a
byte and a few Bools, sampled where it is a 64-bit word or a 64-byte block. -/
def obligations : IO Bool := do
  let finite := checkFinite && checkLanes && checkCerts && checkFinish
  IO.println s!"obligations O1 O1' O2 O3 O7 O8 O10 (exhaustive): {finite}"
  let mut s : UInt64 := 0x9e3779b97f4a7c15
  let mut words := #[(0 : Derive.Bulk.Mask), BitVec.allOnes 64, 0xAAAAAAAAAAAAAAAA, 0x5555555555555555,
    0x8000000000000000, 1, 0xC000000000000000, 0xFFFFFFFF00000000, 0x7FFFFFFFFFFFFFFF]
  for _ in [0:100000] do
    s := lcg s; let a := s
    s := lcg s; let b := s
    s := lcg s
    -- sparse, dense and run-heavy words
    let w := match s % 3 with
      | 0 => a &&& b
      | 1 => a ||| b
      | _ => a
    words := words.push (BitVec.ofNat 64 w.toNat)
  let wordsOk := words.all fun w => checkWords w false && checkWords w true
  IO.println s!"obligations O4 O5 O6 ({words.size} words x 2 carries): {wordsOk}"
  let alphabet := [0x22, 0x5c, 0x5b, 0x3a, 0x2c, 0x20, 0x0a, 0x61, 0x31, 0x01, 0xff, 0x22, 0x5c]
  let mut blocksOk := true
  let mut tried := 0
  for _ in [0:20000] do
    s := lcg s
    let r := ((s >>> 40) % 64).toNat + 1
    let k := ((s >>> 20) % 32).toNat
    let st : State := { escaped := k.testBit 0, inside := k.testBit 1, boundary := k.testBit 2,
                        failed := false, any := k.testBit 4 }
    let c : Carry := { escape := st.escaped, inside := st.inside,
                       scalar := if st.inside then k.testBit 3 else !st.boundary }
    let mut bytes := #[]
    for i in [0:64] do
      s := lcg s
      bytes := bytes.push (if i < r then BitVec.ofNat 8 alphabet[((s >>> 33) % 13).toNat]! else space)
    let blk : Vector Byte 64 := Vector.ofFn fun i => bytes.getD i.val space
    tried := tried + 1
    blocksOk := blocksOk && checkBlock blockStep c st blk r && checkBlock blockStepFast c st blk r
  IO.println s!"obligation O9 ({tried} blocks, general and fast step): {blocksOk}"
  return finite && wordsOk && blocksOk

def args (xs : List String) (flag : String) : Option String :=
  match xs.dropWhile (· ≠ flag) with
  | _ :: v :: _ => some v
  | _ => none

def writeCase (h : IO.FS.Handle) (c : List Byte) : IO Unit := do
  let n := c.length
  h.write ⟨#[n.toUInt8, (n >>> 8).toUInt8, (n >>> 16).toUInt8, (n >>> 24).toUInt8]⟩
  h.write (toBytes c)

/-- Files are read and checked one at a time, so memory stays per file. With
`--dump FILE` the cases are written for `words-index` instead of checked;
with `--words FILE` each case is also compared with that output, in order. -/
def main (argv : List String) : IO UInt32 := do
  let (rb, rn, st) := harnessRandom
  let dumpH ← (args argv "--dump").mapM (IO.FS.Handle.mk · .write)
  let wordsH ← (args argv "--words").mapM (IO.FS.Handle.mk · .read)
  let t ← IO.mkRef ({} : Tally)
  let visit (label : String) (c : List Byte) : IO Unit := do
    match dumpH with
    | some h => writeCase h c
    | none =>
      let w ← wordsH.mapM (·.getLine)
      t.modify (·.case label c w)
  let paths ← match args argv "--list" with
    | some list => readList list
    | none => pure []
  let mut fileCount := 0
  for p in paths do
    let cs ← fileCases p
    fileCount := fileCount + cs.length
    for c in cs do visit p c
  let filesLabel := s!"tracked JSON files ({paths.length}, unchanged + 4 truncations + 3 flips)"
  t.modify fun t => { t with families := t.families.push (filesLabel, fileCount) }
  let fams : List (String × List (List Byte)) := [
    ("harness directed, depth, long exponent, invalid UTF-8 in string", directed),
    ("harness all-small-truncations", truncations),
    ("harness exhaustive-small-byte-flip", substitutions),
    ("harness random-bytes", rb),
    ("harness random-number", rn),
    ("harness generated-structured", st),
    ("offsets 0-130 x 7 shapes", offsets),
    ("backslash runs 1-9 ending at 50-140", backslashRuns),
    ("quotes at 62-64, 127", quotes6364),
    ("exact multiples of 64", multiples),
    ("unterminated strings", unterminated),
    ("raw bytes 0x00-0x20 inside/outside strings at 60-66", controls),
    ("random lexical streams", lexical 20000)]
  for (name, inputs) in fams do
    for c in inputs do visit name c
    t.modify fun t => { t with families := t.families.push (name, inputs.length) }
  if let some h := dumpH then
    h.flush
    IO.println s!"wrote {(← t.get).families.foldl (· + ·.2) 0} cases"
    return 0
  IO.println "reference vs block model and fast-path block model:"
  let ok ← report (← t.get) wordsH.isSome
  let ob ← obligations
  return if ok && ob then 0 else 1
