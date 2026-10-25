import Validator.Showcase.FragmentV1Lemmas
import Validator.Showcase.FragmentV1Example

/-!
[observed] Directed executable semantics checks; these are not S3 discharges.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — closed scalar/loop/call semantics.
-/
namespace Validator.Showcase.FragmentV1.Tests

instance : BEq (EvalM Value) where
  beq
    | .ok a, .ok b => decide (a = b)
    | .error a, .error b => a == b
    | _, _ => false

def u (w : Width) (n : Nat) : Expr := .lit (.bits w (BitVec.ofNat w.bits n))
def signed (w : Width) (n : Int) : Expr := .lit (.bits w (BitVec.ofInt w.bits n))
def site : Site := ⟨"directed.lsr", 17, 3, []⟩
def u64 := u .w64

def entry : EntryBinding := {
  function := "main", source := "b", logicalLength := "n", tokens := "toks"
  tokenCapacity := "cap", refusals := "refs", levels := "levels", saved := "saved"
  frameArea := "frames", frameBytes := 0 }

def byteLayout : Layout := ⟨"u8", 1, 1, [⟨"value", 0, .int .w8 .unsigned⟩]⟩
def program (functions : List Function) : Program := {
  provenance := ⟨"fragment-v1", "directed", "unfrozen", "unfrozen", [], []⟩
  layouts := [byteLayout], constants := [], functions, entry }

def fn (body : Stmt) (locals : List Local := []) (results : List Ty := []) : Function :=
  ⟨"main", "directed", locals, [], results, body⟩

def local64 (n : String) : Local := ⟨n, .int .w64 .unsigned .size, n⟩
def emptyMem : Mem := fun _ => 0

def execute (p : Program) (name : Name := "main") (fuel : Nat := 200)
    (inputs : List (Name × Value) := []) (buffers : List Buffer := [])
    (mem : Mem := emptyMem) (init : Addr → Bool := fun _ => false) : EvalM Result := do
  pure (run p fuel (← start p name inputs buffers mem init))

def outcome (result : EvalM Result) : Outcome :=
  match result with | .ok r => r.outcome | .error e => .malformed e

def ret64 (n : Nat) : Outcome := .returned [.bits .w64 (BitVec.ofNat 64 n)]

def expression (e : Expr) : EvalM Value := eval ⟨"", [], [], []⟩ { mem := emptyMem, initialized := fun _ => false } e

def arithmeticCases : List (String × Bool) := (Width.w8 :: [.w16, .w32, .w64]).flatMap fun w =>
  let max := 2^w.bits - 1
  let min : Int := -(2^(w.bits - 1) : Nat)
  [(s!"{repr w}: wrapping add", expression (.binary .add .unsigned (u w max) (u w 1)) == .ok (.bits w 0)),
   (s!"{repr w}: wrapping sub", expression (.binary .sub .unsigned (u w 0) (u w 1)) == .ok (.bits w (BitVec.ofNat w.bits max))),
   (s!"{repr w}: signed comparison", expression (.binary .lt .signed (signed w (-1)) (u w 0)) == .ok (.bool true)),
   (s!"{repr w}: unsigned comparison", expression (.binary .lt .unsigned (signed w (-1)) (u w 0)) == .ok (.bool false)),
   (s!"{repr w}: arithmetic shift", expression (.binary .shr .signed (signed w min) (u .w64 (w.bits - 1))) == .ok (.bits w (BitVec.ofInt w.bits (-1)))),
   (s!"{repr w}: logical shift", expression (.binary .shr .unsigned (signed w min) (u .w64 (w.bits - 1))) == .ok (.bits w 1)),
   (s!"{repr w}: zero ctz", expression (.unary .ctz .unsigned (u w 0)) == .ok (.bits .w32 64)),
   (s!"{repr w}: zero clz", expression (.unary .clz .unsigned (u w 0)) == .ok (.bits .w32 64))]

def ann : LoopAnn := ⟨"scan", [⟨.binary .le .unsigned (.local "i") (u64 3), site⟩],
  .binary .sub .unsigned (u64 3) (.local "i"), site, [], [], []⟩
def increment (n : Name) : Stmt := .assign n (.binary .add .unsigned (.local n) (u64 1))
def loop (body : Stmt) : Stmt := .while .skip (.binary .lt .unsigned (.local "i") (u64 3)) ann body

def loopProgram (body : Stmt) : Program := program [fn
  (block [.assign "i" (u64 0), loop body, .ret [.local "i"]]) [local64 "i"] [.int .w64 .unsigned .size]]

def mutator : Function := {
  name := "mutator", declarationId := "mutator", locals := [local64 "x", local64 "snapshot"]
  params := [.value "snapshot", .inout ["x"]], results := [.int .w64 .unsigned .size]
  body := block [increment "x", .ret [.local "snapshot"]] }

def callProgram (args : List CallArg) : Program := program [mutator, fn
  (block [.assign "i" (u64 7), .call ["r"] "mutator" args site,
    .ret [.binary .add .unsigned (.local "i") (.local "r")]])
  [local64 "i", local64 "r"] [.int .w64 .unsigned .size]]

def laterReader : Function := { mutator with params := [.inout ["x"], .value "snapshot"] }

def duplicateMutator : Function := { mutator with
  locals := [local64 "x", local64 "y"]
  params := [.inout ["x"], .inout ["y"]], results := [], body := .ret [] }

def runCases : List (String × Bool) := [
  ("short-circuit and", expression (.andThen (.lit (.bool false)) (.local "missing")) == .ok (.bool false)),
  ("short-circuit or", expression (.orElse (.lit (.bool true)) (.local "missing")) == .ok (.bool true)),
  ("narrow unsigned clz uses 64 bits", expression (.unary .clz .unsigned (u .w8 255)) == .ok (.bits .w32 56)),
  ("narrow signed clz sign-extends", expression (.unary .clz .signed (signed .w8 (-128))) == .ok (.bits .w32 0)),
  ("signed division truncates toward zero", expression (.binary .div .signed (signed .w8 (-7)) (u .w8 3)) == .ok (.bits .w8 (BitVec.ofInt 8 (-2)))),
  ("signed remainder follows dividend", expression (.binary .rem .signed (signed .w8 (-7)) (u .w8 3)) == .ok (.bits .w8 (BitVec.ofInt 8 (-1)))),
  ("source size overflow fact", expression (.safe .add .unsigned (u64 (2^53-1)) (u64 1) 0 (2^53-1)) == .ok (.bool false)),
  ("source i53 lower bound", expression (.inRange .signed (signed .w64 (-(2^53 : Nat))) (-(2^53-1 : Int)) (2^53-1)) == .ok (.bool false)),
  ("width shift guard", expression (.safe .shl .unsigned (u .w8 1) (u .w8 8) 0 255) == .ok (.bool false)),
  ("negative shift guard", expression (.safe .shr .signed (signed .w8 (-1)) (signed .w8 (-1)) (-128) 127) == .ok (.bool false)),
  ("division zero guard", outcome (execute (program [fn (.guard (.safe .div .unsigned (u .w8 1) (u .w8 0) 0 255) site "E_DIVIDE_BY_ZERO")])) == .guardFailure site "E_DIVIDE_BY_ZERO"),
  ("fact is not assumed", outcome (execute (program [fn (.fact ⟨"false", .lit (.bool false), .entry, site⟩)])) == .annotationFailure .fact site),
  ("zero budget is exhaustion", outcome (execute (program [fn (.guard (.lit (.bool false)) site "assert")]) "main" 0) == .exhausted),
  ("budget reaches failure", outcome (execute (program [fn (.guard (.lit (.bool false)) site "assert")]) "main" 1) == .guardFailure site "assert"),
  ("annotated loop", outcome (execute (loopProgram (increment "i"))) == ret64 3),
  ("continue checks rank", outcome (execute (loopProgram (.seq (increment "i") .continueLoop))) == ret64 3),
  ("break exits nearest loop", outcome (execute (loopProgram .breakLoop)) == ret64 0),
  ("nondecreasing rank fails", outcome (execute (loopProgram .skip)) == .annotationFailure .decrease site),
  ("invariant failure distinct", outcome (execute (loopProgram (.assign "i" (u64 4)))) == .annotationFailure .invariant site),
  ("loop exhaustion distinct", outcome (execute (loopProgram (increment "i")) "main" 4) == .exhausted),
  ("value snapshot then true inout", outcome (execute (callProgram [.value (.local "i"), .inout ["i"]])) == ret64 15),
  ("read after reservation rejected", outcome (execute
    { callProgram [.inout ["i"], .value (.local "i")] with functions :=
      [laterReader, (callProgram [.inout ["i"], .value (.local "i")]).functions[1]'(by decide)] }) ==
      .malformed "read of reserved inout root"),
  ("repeated inout rejected", outcome (execute (program [duplicateMutator, fn
    (block [.assign "i" (u64 0), .call [] "mutator" [.inout ["i"], .inout ["i"]] site])
    [local64 "i"]])) == .malformed "aliased inout root"),
  ("loop exit outside loop", outcome (execute (program [fn .continueLoop])) == .malformed "loop exit outside loop"),
  ("recursive call rejected", outcome (execute (program [fn (.call [] "main" [] site)])) == .malformed "recursive call")]

def sourceBuffer : Buffer := ⟨"b", "source", .source, 100, 3, "u8", false⟩
def sourceMem : Mem := fun a => if a = 100 then 65 else if a = 101 then 66 else 10

def atResult (i : Nat) : EvalM Result := execute (program [Example.atFunction]) "at" 40
  [("i", .bits .w64 (BitVec.ofNat 64 i))] [sourceBuffer] sourceMem (fun _ => true)

def accessCases : List (String × Bool) := [
  ("real at function load", outcome (atResult 1) == .returned [.bits .w8 66]),
  ("real at out of bounds returns zero", outcome (atResult 3) == .returned [.bits .w8 0]),
  ("load event", match atResult 1 with | .ok r => r.config.state.accesses.length == 1 && (r.config.state.accesses[0]?).map (·.addr) == some 101 | _ => false),
  ("skipped load has no event", match atResult 3 with | .ok r => r.config.state.accesses.isEmpty | _ => false),
  ("uninitialized load fails fact", outcome (execute (program [Example.atFunction]) "at" 40
    [("i", .bits .w64 1)] [sourceBuffer]) == .annotationFailure .fact ⟨"scan.lsr", 32, 5, []⟩),
  ("read-only store rejected", outcome (execute (program [fn
    (.store "b" (u64 0) "value" (u .w8 9) (.guard site "write"))]) "main" 20 []
    [sourceBuffer]) == .guardFailure site "write"),
  ("source extent cannot wrap", outcome (execute (program [Example.atFunction]) "at" 40
    [("i", .bits .w64 0)] [{ sourceBuffer with base := BitVec.ofNat 64 (2^64-2) }]
    sourceMem (fun _ => true)) == .annotationFailure .fact ⟨"scan.lsr", 32, 5, []⟩)]

def checked (p : Program) : Bool := match p.validate with | .ok () => true | _ => false

def nestedProgram : Program := program [fn
  (block [.assign "i" (u64 0), .assign "j" (u64 0),
    loop (block [.assign "j" (u64 0),
      .while .skip (.binary .lt .unsigned (.local "j") (u64 2))
        ⟨"inner", [⟨.binary .le .unsigned (.local "j") (u64 2), site⟩],
          .binary .sub .unsigned (u64 2) (.local "j"), site, [], [], []⟩
        (.seq (increment "j") .breakLoop),
      increment "i", .continueLoop, .assign "i" (u64 99)]),
    .ret [.binary .add .unsigned (.local "i") (.local "j")]])
  [local64 "i", local64 "j"] [.int .w64 .unsigned .size]]

def prepProgram : Program := program [fn
  (block [.assign "i" (u64 0), .assign "k" (u64 0),
    .while (increment "k") (.binary .lt .unsigned (.local "i") (u64 3)) ann (increment "i"),
    .ret [.local "k"]]) [local64 "i", local64 "k"] [.int .w64 .unsigned .size]]

def mutateAgain : Function := { mutator with
  name := "again", params := [.inout ["x"]], results := [], body := increment "x" }
def forwarder : Function := { mutateAgain with name := "forward", body := .call [] "again" [.inout ["x"]] site }
def forwardingProgram : Program := program [mutateAgain, forwarder, fn
  (block [.assign "i" (u64 7), .call [] "forward" [.inout ["i"]] site, .ret [.local "i"]])
    [local64 "i"] [.int .w64 .unsigned .size]]

def twoBorrows : Function := {
  name := "borrow", declarationId := "borrow", locals := []
  params := [.buffer ⟨"write", "u8", true⟩, .buffer ⟨"read", "u8", false⟩]
  results := [], body := .ret [] }
def borrowProgram : Program := program [twoBorrows, fn
  (.call [] "borrow" [.buffer "b", .buffer "b"] site)]
def writableBuffer : Buffer := { sourceBuffer with role := .tokens, writable := true }

def scratchProgram : Program := { program [fn
  (block [.store "s" (u64 0) "indent" (u64 42) (.guard site "bounds"),
    .store "s" (u64 0) "attributes" (.lit (.bool true)) (.guard site "bounds"),
    .load "i" "s" (u64 0) "indent" (.fact "initialized" .source site), .ret [.local "i"]])
    [local64 "i"] [.int .w64 .unsigned .size]] with layouts := [byteLayout, levelLayout] }
def scratchBuffer : Buffer := ⟨"s", "scratch", .levels, 256, 1, "Level", true⟩
def scratchResult : EvalM Result := execute scratchProgram "main" 80 [] [scratchBuffer]

def laneBuffer (length : Nat) : Buffer := ⟨"b", "bytes", .tokens, 100, length, "u8", true⟩
def laneProgram (body : Stmt) : Program := program [fn body [⟨"v", .lane128, "v"⟩]]
def laneStore (offset : Nat) : Stmt := .storeLane "b" (u64 offset)
  (.lane .fromHalves [u64 0x0807060504030201, u64 0x100f0e0d0c0b0a09]) (.guard site "lane-bounds")

def observationInput : EntryInput := {
  source := 0, tokens := 100, refusals := 200, scratch := 1024, frames := 200000,
  n := 10, tokenCapacity := 21 }

/-- Only the refusal prefix is visible despite arbitrary token/scratch writes. -/
def refusalMem : Mem := emptyMem.writeLE 200 12 (1 : BitVec 96)
def changedHiddenMem : Mem := (refusalMem.writeLE 100 16 (2 : V128)).writeLE 1024 8 99

def extendedCases : List (String × Bool) := [
  ("static positive loop", checked (loopProgram (increment "i"))),
  ("static positive real at", checked { program [Example.atFunction] with entry := { entry with function := "at" } }),
  ("static alias rejected", !checked (program [duplicateMutator, fn
    (block [.assign "i" (u64 0), .call [] "mutator" [.inout ["i"], .inout ["i"]] site]) [local64 "i"]])),
  ("static dead alias rejected", !checked (program [duplicateMutator, fn
    (.ite .skip (.lit (.bool false)) (.call [] "mutator" [.inout ["i"], .inout ["i"]] site) .skip) [local64 "i"]])),
  ("static dead recursion rejected", !checked (program [fn
    (.ite .skip (.lit (.bool false)) (.call [] "main" [] site) .skip)])),
  ("static type mismatch rejected", !checked (program [fn (.assign "i" (.lit (.bool true))) [local64 "i"]])),
  ("static unannotated loop rejected", !checked (program [fn
    (.while .skip (.lit (.bool false)) { ann with invariants := [] } .skip) [local64 "i"]])),
  ("distinct record fields still overlap", outcome (execute (program [duplicateMutator, fn
    (.call [] "mutator" [.inout ["s.a"], .inout ["s.b"]] site)
    [⟨"s.a", .int .w64 .unsigned .size, "s"⟩, ⟨"s.b", .int .w64 .unsigned .size, "s"⟩]])) ==
      .malformed "inout must borrow one complete root"),
  ("mutable/shared same buffer rejected", outcome (execute borrowProgram "main" 40 [] [writableBuffer]) == .malformed "aliased buffer borrow"),
  ("nested break and outer continue", outcome (execute nestedProgram "main" 300) == ret64 4),
  ("nested program statically valid", checked nestedProgram),
  ("test preparation reruns for final false test", outcome (execute prepProgram) == ret64 4),
  ("return exits annotated loop", outcome (execute (loopProgram (.ret [u64 99])) ) == ret64 99),
  ("negative rank distinguished on admitted iteration", outcome (execute (program [fn
    (.while .skip (.lit (.bool true)) { ann with invariants := [⟨.lit (.bool true), site⟩], rank := .cast .w64 .signed (signed .w64 (-1)) } .skip)])) == .annotationFailure .rank site),
  ("large unsigned rank is nonnegative", outcome (execute (program [fn
    (.while .skip (.lit (.bool false)) { ann with invariants := [⟨.lit (.bool true), site⟩], rank := u64 (2^63) } .skip)])) == .normal),
  ("inout root identity survives forwarding", outcome (execute forwardingProgram) == ret64 8),
  ("forwarding program statically valid", checked forwardingProgram),
  ("scratch initialization/read", outcome scratchResult == ret64 42),
  ("scratch field events", match scratchResult with | .ok r => r.config.state.accesses.length == 3 | _ => false),
  ("scratch padding remains uninitialized", match scratchResult with
    | .ok r => r.config.state.initialized 256 && r.config.state.initialized 264 && !r.config.state.initialized 265
    | _ => false),
  ("lane halves low first", expression (.lane .low64 [.lane .fromHalves [u64 17, u64 29]]) == .ok (.bits .w64 17)),
  ("lane halves high", expression (.lane .high64 [.lane .fromHalves [u64 17, u64 29]]) == .ok (.bits .w64 29)),
  ("whole-range lane store fails before writes", match execute (laneProgram (laneStore 1)) "main" 40 [] [laneBuffer 16] with
    | .ok r => r.outcome == .guardFailure site "lane-bounds" && r.config.state.accesses.isEmpty && r.config.state.mem 101 == 0
    | _ => false),
  ("whole-range lane store byte order", match execute (laneProgram (laneStore 0)) "main" 40 [] [laneBuffer 16] with
    | .ok r => r.outcome == .normal && r.config.state.mem 100 == 1 && r.config.state.mem 115 == 16 && r.config.state.accesses.length == 1
    | _ => false),
  ("lane load all bytes initialized", outcome (execute (laneProgram (.loadLane "v" "b" (u64 0) (.guard site "init"))) "main" 40 [] [laneBuffer 16]
    emptyMem (fun a => a.toNat < 115)) == .guardFailure site "init"),
  ("refusal observation hides tokens/scratch", decide (observe observationInput refusalMem 3 1 10 = observe observationInput changedHiddenMem 3 1 10)),
  ("refusal counts remain visible", decide (observe observationInput refusalMem 3 1 10 ≠ observe observationInput changedHiddenMem 4 1 10)),
  ("success observation sees tokens", decide (observe observationInput refusalMem 1 0 10 ≠ observe observationInput changedHiddenMem 1 0 10)),
  ("UTF-8 valid boundary values", utf8 [0, 127, 194, 128, 223, 191, 224, 160, 128, 237, 159, 191, 244, 143, 191, 191]),
  ("UTF-8 overlong rejected", !utf8 [192, 128]),
  ("UTF-8 surrogate rejected", !utf8 [237, 160, 128]),
  ("UTF-8 out of Unicode rejected", !utf8 [244, 144, 128, 128])]

def poolReader : Function := {
  name := "poolReader", declarationId := "poolReader", locals := [⟨"d", .int .w8 .unsigned, "d"⟩]
  params := [], results := [.int .w8 .unsigned]
  body := block [.load "d" "$digits" (u64 1) "value" (.fact "pool index" .entry site), .ret [.local "d"]] }
def poolProgram : Program := { program [poolReader, fn
  (block [.call ["d"] "poolReader" [] site, .ret [.local "d"]])
  [⟨"d", .int .w8 .unsigned, "d"⟩] [.int .w8 .unsigned]] with
    constants := [⟨"$digits", [1, 7, 9], 1⟩] }
def poolBuffer : Buffer := ⟨"$digits", "$digits", .constant, 500, 3, "u8", false⟩

def emptyLexer : Function := {
  name := "main", declarationId := "emptyLexer", locals := [local64 "n", local64 "cap"]
  params := [.buffer ⟨"b", "u8", false⟩, .value "n", .buffer ⟨"toks", "Token", true⟩,
    .value "cap", .buffer ⟨"refs", "Refusal", true⟩,
    .buffer ⟨"levels", "Level", true⟩, .buffer ⟨"saved", "Level", true⟩]
  results := List.replicate 3 (.int .w64 .unsigned .size)
  body := .ret [u64 0, u64 0, .local "n"] }
def entryProgram : Program := { program [emptyLexer] with
  layouts := [sourceLayout, tokenLayout, refusalLayout, levelLayout] }
def emptyInput : EntryInput := { observationInput with
  source := 1000, tokens := 2000, refusals := 3000, scratch := 4096, n := 0, tokenCapacity := 1 }

def bundleMutator : Function := {
  name := "bundle", declarationId := "bundle"
  locals := [⟨"a", .int .w64 .unsigned, "pair"⟩, ⟨"b", .int .w64 .unsigned, "pair"⟩]
  params := [.inout ["a", "b"]], results := [], body := .ret [] }
def swappedBundle : Program := program [bundleMutator, fn
  (.call [] "bundle" [.inout ["p.b", "p.a"]] site)
  [⟨"p.a", .int .w64 .unsigned, "p"⟩, ⟨"p.b", .int .w64 .unsigned, "p"⟩]]

def finalCases : List (String × Bool) := [
  ("pool may lie inside read-only image", decide (Region.Compatible
    ⟨"$image", .constant, 500, 512, 4, false⟩ ⟨"$digits", .constant, 700, 309, 1, false⟩)),
  ("mutable region cannot overlap image", decide (¬ Region.Compatible
    ⟨"$image", .constant, 500, 512, 4, false⟩ ⟨"scratch", .frames, 700, 64, 8, true⟩)),
  ("constant pool exact placement", poolsMatch poolProgram { observationInput with pools := [⟨"$digits", 500⟩] }
    (fun a => if a = 500 then 1 else if a = 501 then 7 else if a = 502 then 9 else 0)),
  ("constant pool wrong bytes rejected", !poolsMatch poolProgram { observationInput with pools := [⟨"$digits", 500⟩] } emptyMem),
  ("ambiguous pool placement rejected", !poolsMatch poolProgram { observationInput with pools := [⟨"$digits", 600⟩, ⟨"$digits", 500⟩] }
    (fun a => if a = 500 then 1 else if a = 501 then 7 else if a = 502 then 9 else 0)),
  ("permuted inout fields rejected", !checked swappedBundle),
  ("source size shift count guard", expression (.andThen (.inRange .unsigned (u64 53) 0 52)
    (.safe .shl .unsigned (u64 0) (u64 53) 0 (2^53-1))) == .ok (.bool false)),
  ("source i53 shift count guard", expression (.andThen (.inRange .unsigned (u64 54) 0 53)
    (.safe .shr .signed (u64 0) (u64 54) (-(2^53-1 : Int)) (2^53-1))) == .ok (.bool false)),
  ("pool forwarded to direct callee", outcome (execute poolProgram "main" 60 [] [poolBuffer]
    (fun a => if a = 501 then 7 else 0) (fun a => 500 ≤ a.toNat && a.toNat < 503)) == .returned [.bits .w8 7]),
  ("pool load statically typed", checked poolProgram),
  ("constant write statically rejected", !checked { poolProgram with functions := [fn
    (.store "$digits" (u64 0) "value" (u .w8 9) (.guard site "constant-write"))] }),
  ("size wrapping adjustment printed", expression (.binary .and .unsigned
    (.binary .add .unsigned (u64 (2^53-1)) (u64 1)) (u64 (2^53-1))) == .ok (.bits .w64 0)),
  ("i53 wrapping adjustment printed", expression (.binary .add .signed
    (.binary .sub .signed (signed .w64 (-(2^53-1 : Int))) (u64 1)) (u64 (2^54-1))) == .ok (.bits .w64 (BitVec.ofNat 64 (2^53-1)))),
  ("invalid source kind width rejected", !checked (program [fn .skip [⟨"bad", .int .w8 .unsigned .size, "bad"⟩]])),
  ("canonical entry binding", match entryStart entryProgram emptyInput (fun _ => 10) with
    | .ok c => decide (observeResult emptyInput (run entryProgram 20 c) = some (observe emptyInput (fun _ => 10) 0 0 0))
    | _ => false),
  ("source padding readable, scratch uninitialized", entryInitialized entryProgram emptyInput 1063 &&
    !entryInitialized entryProgram emptyInput 1064 && !entryInitialized entryProgram emptyInput 4096)]

-- [observed] The lexer forwards b through direct calls while constants remain global.
def bufferForwarder : Function := {
  name := "forward", declarationId := "forward", locals := []
  params := [.buffer ⟨"b", "u8", false⟩], results := [], body := .ret [] }
def bufferCall (callee : Function := bufferForwarder) (args : List CallArg := [.buffer "b"]) : Program :=
  { program [callee, { bufferForwarder with name := "main", body := .call [] "forward" args site }] with
    constants := [⟨"$digits", [1, 7, 9], 1⟩] }

def staticBorrowCaller : Function := { bufferForwarder with
  name := "main", params := [.buffer ⟨"b", "u8", true⟩]
  body := .call [] "borrow" [.buffer "b", .buffer "b"] site }

def integrationCases : List (String × Bool) := [
  ("lexer buffer forwarding with global pool statically accepted", checked bufferCall),
  ("checked buffer call executes", match startChecked bufferCall [] [sourceBuffer, poolBuffer] sourceMem (fun _ => true) with
    | .ok c => (run bufferCall 40 c).outcome == .normal
    | _ => false),
  ("real repeated buffer parameter still rejected", match staticFrame bufferCall { bufferForwarder with name := "main" } with
    | .ok f => match checkStmt (bufferCall { bufferForwarder with
        params := [.buffer ⟨"b", "u8", false⟩, .buffer ⟨"b", "u8", false⟩] }
        [.buffer "b", .buffer "b"]) f 0 (.call [] "forward" [.buffer "b", .buffer "b"] site) with
      | .error message => message == "repeated buffer parameter"
      | _ => false
    | _ => false),
  ("static mutable/shared alias still rejected", match (program [twoBorrows, staticBorrowCaller]).validate with
    | .error message => message == "aliased buffer borrow"
    | _ => false),
  ("buffer parameter cannot shadow global pool", !checked (bufferCall
    { bufferForwarder with params := [.buffer ⟨"$digits", "u8", false⟩] }))]

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — blind-review counterexamples
-- [observed] Pilot eval/expr.rs:422–440 and specification.rs:8–35.
def signedAnn (rank : Expr) : LoopAnn := {
  name := "signed", invariants := [⟨.lit (.bool true), site⟩], rank, site }

def reported (ntok nref consumed : Nat) (init : Addr → Bool := fun _ => true) : Result :=
  ⟨.returned [.bits .w64 (BitVec.ofNat 64 ntok), .bits .w64 (BitVec.ofNat 64 nref),
    .bits .w64 (BitVec.ofNat 64 consumed)],
   ⟨{ mem := emptyMem, initialized := init }, ⟨"main", [], [], []⟩, [], []⟩⟩

def entryForwarding : Program := { entryProgram with
  functions := [bufferForwarder, { emptyLexer with body := block [.call [] "forward" [.buffer "b"] site, emptyLexer.body] }] }

def narrowingProgram : Program := program [bufferForwarder, { bufferForwarder with
  name := "main", params := [.buffer ⟨"b", "u8", true⟩]
  body := .call [] "forward" [.buffer "b"] site }]

def reviewCases : List (String × Bool) := [
  ("break checks exit invariant", outcome (execute (loopProgram
    (block [.assign "i" (u64 4), .breakLoop]))) == .annotationFailure .invariant site),
  ("false initial header skips negative rank", outcome (execute (program [fn
    (.while .skip (.lit (.bool false)) (signedAnn (signed .w64 (-1))) .skip)])) == .normal),
  ("false final header skips negative rank", outcome (execute (program [fn
    (block [.assign "i" (signed .w64 0),
      .while .skip (.binary .eq .signed (.local "i") (signed .w64 0))
        (signedAnn (.local "i")) (.assign "i" (signed .w64 (-1))), .ret []])
    [⟨"i", .int .w64 .signed, "i"⟩]])) == .returned []),
  ("false final header skips nondecrease", outcome (execute (program [fn
    (block [.assign "i" (u64 0),
      .while .skip (.binary .lt .unsigned (.local "i") (u64 1))
        (signedAnn (u64 1)) (increment "i"), .ret []]) [local64 "i"]])) == .returned []),
  ("false header skips rank arithmetic checks", outcome (execute (program [fn
    (.while .skip (.lit (.bool false)) { signedAnn (u64 0) with
      rankChecks := [⟨.lit (.bool false), site⟩] } .skip)])) == .normal),
  ("admitted header checks rank arithmetic", outcome (execute (program [fn
    (.while .skip (.lit (.bool true)) { signedAnn (u64 0) with
      rankChecks := [⟨.lit (.bool false), site⟩] } .skip)])) == .annotationFailure .rank site),
  ("additional source rank must decrease", outcome (execute (program [fn
    (block [.assign "i" (u64 0), .while .skip (.binary .lt .unsigned (.local "i") (u64 3))
      { ann with extraRanks := [⟨u64 1, site⟩] } (increment "i")]) [local64 "i"]])) == .annotationFailure .decrease site),
  ("range source invariants skipped on empty range", outcome (execute (program [fn
    (.while .skip (.lit (.bool false)) { signedAnn (u64 0) with iterationInvariants := [⟨.lit (.bool false), site⟩] } .skip)
    [local64 "i"]])) == .normal),
  ("range source invariant checked on admission", outcome (execute (program [fn
    (.while .skip (.lit (.bool true)) { signedAnn (u64 0) with iterationInvariants := [⟨.lit (.bool false), site⟩] } .skip)
    [local64 "i"]])) == .annotationFailure .invariant site),
  ("explicit range exit invariant checked", outcome (execute (program [fn
    (.invariant ⟨.lit (.bool false), site⟩)])) == .annotationFailure .invariant site),
  ("checkAccess permits initialized read without event", match execute (program [fn
    (.checkAccess "b" (u64 0) ["value"] false (.guard site "access"))]) "main" 20 [] [sourceBuffer]
      sourceMem (fun _ => true) with
    | .ok r => r.outcome == .normal && r.config.state.accesses.isEmpty && r.config.state.mem 100 == 65
    | _ => false),
  ("checkAccess refuses uninitialized read", outcome (execute (program [fn
    (.checkAccess "b" (u64 0) ["value"] false (.guard site "access"))]) "main" 20 [] [sourceBuffer]) == .guardFailure site "access"),
  ("checkAccess refuses readonly write", outcome (execute (program [fn
    (.checkAccess "b" (u64 0) ["value"] true (.guard site "access"))]) "main" 20 [] [sourceBuffer]) == .guardFailure site "access"),
  ("checkAccess refuses bounds as fact", outcome (execute (program [fn
    (.checkAccess "b" (u64 3) ["value"] false (.fact "bounds" .source site))]) "main" 20 [] [sourceBuffer]
      sourceMem (fun _ => true)) == .annotationFailure .fact site),
  ("checkAccess before RHS prevents side effects", match execute (program [fn
    (block [.checkAccess "b" (u64 3) ["value"] true (.guard site "access"),
      .store "b" (u64 0) "value" (u .w8 99) (.guard site "store")])]) "main" 20 [] [writableBuffer]
      sourceMem (fun _ => true) with
    | .ok r => r.outcome == .guardFailure site "access" && r.config.state.mem 100 == 65 && r.config.state.accesses.isEmpty
    | _ => false),
  ("forwarded writable buffer narrows permission", match start narrowingProgram "main" [] [writableBuffer] sourceMem (fun _ => true) with
    | .ok c => match prepareCall narrowingProgram c [] "forward" [.buffer "b"] with
      | .ok callee => match callee.frame.buffer "b" with
        | .ok b => !b.writable && b.region == writableBuffer.region && b.base == writableBuffer.base
        | _ => false
      | _ => false
    | _ => false),
  ("forwarded readonly descriptor refuses store", match start narrowingProgram "main" [] [writableBuffer] sourceMem (fun _ => true) with
    | .ok c => match prepareCall narrowingProgram c [] "forward" [.buffer "b"] with
      | .ok callee => match performStmt narrowingProgram callee (.store "b" (u64 0) "value" (u .w8 99) (.guard site "readonly")) with
        | .ok (.halt out _) => out == .guardFailure site "readonly"
        | _ => false
      | _ => false
    | _ => false),
  ("entryStart with forwarding call", match entryStart entryForwarding emptyInput (fun _ => 10) with
    | .ok c => decide (observeResult emptyInput (run entryForwarding 40 c) = some (observe emptyInput emptyMem 0 0 0))
    | _ => false),
  ("observation refuses excessive token count", (observeResult observationInput (reported 22 0 10)).isNone),
  ("observation refuses excessive refusal count", (observeResult observationInput (reported 0 21 10)).isNone),
  ("observation refuses excessive consumed count", (observeResult observationInput (reported 0 0 11)).isNone),
  ("unwritten first token has no observation", (observeResult observationInput (reported 1 0 10 (fun _ => false))).isNone),
  ("unwritten last byte of second token rejected", (observeResult observationInput (reported 2 0 10 (fun a => a != 131))).isNone),
  ("unwritten last refusal byte rejected", (observeResult observationInput (reported 5 1 10 (fun a => a != 211))).isNone),
  ("written selected token prefix observed", (observeResult observationInput (reported 1 0 10 (fun a => 100 ≤ a.toNat && a.toNat < 116))).isSome),
  ("refusal hides unwritten tokens and tails", (observeResult observationInput (reported 5 1 10 (fun a => 200 ≤ a.toNat && a.toNat < 212))).isSome)]

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — effectful preparation and observable field order
-- [observed] expr.rs expands predicates only at the unary u8 -> bool signature.
-- Two expanded predicate arguments to an ordinary call must still be eager,
-- left to right, even if its body would ignore the second value.
def byteLocal (name : Name) : Local := ⟨name, .int .w8 .unsigned, name⟩
def boolLocal (name : Name) : Local := ⟨name, .bool, name⟩
def prepSite (line : Nat) : Site := { site with line }
def failingLoad (dst : Name) (i line : Nat) : Stmt :=
  .load dst "b" (u64 i) "value" (.guard (prepSite line) "E_BOUNDS")
def shortCircuitPrep (left isAnd : Bool) : Program := program [fn
  (.ite .skip (.lit (.bool left))
    (if isAnd then failingLoad "byte" 3 21 else .ret [])
    (if isAnd then .ret [] else failingLoad "byte" 3 21)) [byteLocal "byte"]]

def firstPredicate : Function := {
  name := "first", declarationId := "first", locals := [boolLocal "a", boolLocal "b"]
  params := [.value "a", .value "b"], results := [.bool], body := .ret [.local "a"] }
def predicatePrep : Program := program [firstPredicate, fn (block [
  failingLoad "first" 0 31,
  .assign "arg1" (.binary .eq .unsigned (.local "first") (u .w8 65)),
  failingLoad "second" 1 32,
  .assign "arg2" (.binary .eq .unsigned (.local "second") (u .w8 66)),
  .call ["r"] "first" [.value (.local "arg1"), .value (.local "arg2")] site,
  .ret [.local "r"]])
  [byteLocal "first", byteLocal "second", boolLocal "arg1", boolLocal "arg2", boolLocal "r"] [.bool]]

def fieldStoreProgram : Program := { program [fn (block [
  .checkAccess "t" (u64 0) ["start", "end", "line", "col_kind"] true (.guard site "target"),
  .store "t" (u64 0) "start" (u .w32 0x04030201) (.guard (prepSite 41) "store"),
  .store "t" (u64 0) "end" (u .w32 0x08070605) (.guard (prepSite 42) "store"),
  .store "t" (u64 0) "line" (u .w32 0x0c0b0a09) (.guard (prepSite 43) "store"),
  .store "t" (u64 0) "col_kind" (u .w32 0x100f0e0d) (.guard (prepSite 44) "store"), .ret []])]
  with layouts := [tokenLayout] }
def fieldStoreResult : EvalM Result := execute fieldStoreProgram "main" 100 []
  [⟨"t", "tokens", .tokens, 256, 1, "Token", true⟩]

def orderCases : List (String × Bool) := [
  ("effectful and skips failing operand preparation", match execute (shortCircuitPrep false true) "main" 40 [] [sourceBuffer] with
    | .ok r => r.outcome == .returned [] && r.config.state.accesses.isEmpty | _ => false),
  ("effectful or skips failing operand preparation", match execute (shortCircuitPrep true false) "main" 40 [] [sourceBuffer] with
    | .ok r => r.outcome == .returned [] && r.config.state.accesses.isEmpty | _ => false),
  ("effectful and taken operand really fails", outcome (execute (shortCircuitPrep true true) "main" 40 [] [sourceBuffer]) == .guardFailure (prepSite 21) "E_BOUNDS"),
  ("effectful or taken operand really fails", outcome (execute (shortCircuitPrep false false) "main" 40 [] [sourceBuffer]) == .guardFailure (prepSite 21) "E_BOUNDS"),
  ("eager predicate arguments snapshot first before failing second", match execute predicatePrep "main" 80 [] [sourceBuffer] sourceMem (fun a => a == 100) with
    | .ok r => r.outcome == .guardFailure (prepSite 32) "E_BOUNDS" &&
      r.config.frame.read r.config.state "arg1" == .ok (.bool true) &&
      r.config.state.accesses.reverse.map (·.addr) == [100]
    | _ => false),
  ("first predicate argument failure prevents second preparation", match execute predicatePrep "main" 80 [] [sourceBuffer] sourceMem with
    | .ok r => r.outcome == .guardFailure (prepSite 31) "E_BOUNDS" && r.config.state.accesses.isEmpty
    | _ => false),
  ("record stores follow declaration order", match fieldStoreResult with
    | .ok r => r.outcome == .returned [] &&
      r.config.state.accesses.reverse.map (·.addr) == [256, 260, 264, 268] &&
      r.config.state.accesses.reverse.map (·.site.line) == [41, 42, 43, 44] &&
      r.config.state.accesses.all (fun a => a.write && a.bytes == 4) &&
      (List.range 16).all (fun i => r.config.state.mem (BitVec.ofNat 64 (256+i)) == BitVec.ofNat 8 (i+1))
    | _ => false)]

-- [observed] Constructor-level counterpart of numeric.rs's printed modular loop.
-- Pilot values are cross-checked using the actual producer in fragment_compare_tests.rs.
def i53Local (name : Name) : Local := ⟨name, .int .w64 .signed .i53, name⟩
def i53Modulus : Int := 2^54-1
def i53Hi : Int := 2^53-1
def i53Binary (op : BinOp) (a b : Expr) : Expr := .binary op .signed a b
def i53Reduce (name : Name) : Stmt := .ite .skip
  (i53Binary .ge (.local name) (signed .w64 i53Modulus))
  (.assign name (i53Binary .sub (.local name) (signed .w64 i53Modulus))) .skip

def i53Mul : Function := {
  name := "main", declarationId := "i53Mul"
  locals := ["a", "b", "x", "y", "acc"].map i53Local
  params := [.value "a", .value "b"], results := [.int .w64 .signed .i53]
  body := block [
    .assign "x" (.local "a"), .assign "y" (.local "b"),
    .ite .skip (i53Binary .lt (.local "x") (u64 0))
      (.assign "x" (i53Binary .add (.local "x") (signed .w64 i53Modulus))) .skip,
    .ite .skip (i53Binary .lt (.local "y") (u64 0))
      (.assign "y" (i53Binary .add (.local "y") (signed .w64 i53Modulus))) .skip,
    .assign "acc" (u64 0),
    .while .skip (i53Binary .gt (.local "y") (u64 0))
      ⟨"i53 modular multiplication", [⟨.inRange .signed (.local "y") 0 (i53Modulus-1), site⟩], .local "y", site, [], [], []⟩
      (block [
        .ite .skip (i53Binary .ne (i53Binary .and (.local "y") (u64 1)) (u64 0))
          (block [.assign "acc" (i53Binary .add (.local "acc") (.local "x")), i53Reduce "acc"]) .skip,
        .assign "x" (i53Binary .add (.local "x") (.local "x")), i53Reduce "x",
        .assign "y" (i53Binary .shr (.local "y") (u64 1))]),
    .ite .skip (i53Binary .gt (.local "acc") (signed .w64 i53Hi))
      (.assign "acc" (i53Binary .sub (.local "acc") (signed .w64 i53Modulus))) .skip,
    .ret [.local "acc"]] }

def i53Operands : List Int := [-i53Hi, -i53Hi+1, -2, -1, 0, 1, 2, i53Hi-1, i53Hi]
def i53MulCases : List (String × Bool) := i53Operands.flatMap fun a => i53Operands.map fun b =>
  -- Pilot numbers.rs:132–134 multiplies reduced u128 residues, then rem_euclid.
  let expected := (a*b+i53Hi) % i53Modulus - i53Hi
  (s!"i53 wrapping multiply {a} * {b}", outcome (execute (program [i53Mul]) "main" 6000
    [("a", .bits .w64 (BitVec.ofInt 64 a)), ("b", .bits .w64 (BitVec.ofInt 64 b))]) ==
      .returned [.bits .w64 (BitVec.ofInt 64 expected)])

-- Kernel checks the review counterexamples as well as executing the test list.
theorem review_regressions : reviewCases.all Prod.snd = true := by decide +kernel
#print axioms review_regressions

def tests : IO Unit := do
  let cases := arithmeticCases ++ runCases ++ accessCases ++ extendedCases ++ finalCases ++ integrationCases ++ reviewCases ++ orderCases ++ i53MulCases
  let mut failures := 0
  for (name, passed) in cases do
    if !passed then
      failures := failures + 1
      IO.println s!"FAIL: {name}"
  IO.println s!"FragmentV1: {cases.length - failures}/{cases.length} passed; {failures} failed"
  if failures > 0 then throw (IO.userError "FragmentV1 semantic tests failed")

#eval tests
end Validator.Showcase.FragmentV1.Tests
