import Validator.Lower.FragmentV1Alloc.Compiler
import Validator.Showcase.LexerS3
import Lean

/-!
Unverified shape candidates; no theorem, receipt or frozen-file write.
-- @ref LLP 0002.003#118-s4-the-route — measure function-local IR refinements before allocator proofs.
-/
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 0

abbrev Env := List (Name × Expr)
def loc (n : Name) : Expr := .local n
def bits (w : Width) (n : Nat) : Expr := .lit (.bits w (BitVec.ofNat w.bits n))
def bin (op : BinOp) (a b : Expr) : Expr := .binary op .unsigned a b
def eq (a b : Expr) : Expr := bin .eq a b
def same (a b : Expr) : Bool := reprStr a == reprStr b

def exprNames : Expr → List Name
  | .local n => [n]
  | .unary _ _ a | .boolNot a | .cast _ _ a | .inRange _ a .. => exprNames a
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b .. => exprNames a ++ exprNames b
  | .lane _ es => es.flatMap exprNames
  | _ => []

def subst (env : Env) : Expr → Expr
  | .local n => (env.lookup n).getD (.local n)
  | .unary o s a => .unary o s (subst env a)
  | .binary o s a b => .binary o s (subst env a) (subst env b)
  | .andThen a b => match subst env a, subst env b with
    | .lit (.bool true), b => b
    | .lit (.bool false), _ => .lit (.bool false)
    | a, .lit (.bool true) => a
    | a, b => .andThen a b
  | .orElse a b => match subst env a, subst env b with
    | .lit (.bool false), b => b
    | .lit (.bool true), _ => .lit (.bool true)
    | a, .lit (.bool false) => a
    | a, b => .orElse a b
  | .boolNot a => .boolNot (subst env a)
  | .cast w s a => .cast w s (subst env a)
  | .inRange s a lo hi => .inRange s (subst env a) lo hi
  | .safe o s a b lo hi => .safe o s (subst env a) (subst env b) lo hi
  | .lane o es => .lane o (es.map (subst env))
  | e => e

def mux (c y n : Expr) : Expr :=
  if same y n then y else if same c n then .andThen c y else if same c y then .orElse c n
  else match y, n with
    | .lit (.bool true), _ => .orElse c n
    | _, .lit (.bool false) => .andThen c y
    | .lit (.bool false), _ => .andThen (.boolNot c) n
    | _, .lit (.bool true) => .orElse (.boolNot c) y
    | _, _ => .orElse (.andThen c y) (.andThen (.boolNot c) n)

def writes : Stmt → List Name
  | .assign n _ | .load n .. | .loadLane n .. => [n]
  | .call ns .. => ns
  | .seq a b => writes a ++ writes b
  | .ite p _ y n => writes p ++ writes y ++ writes n
  | .while p _ _ b => writes p ++ writes b
  | _ => []

-- Only pure predicate preparation is evaluated; guards retain their original
-- conditional positions with substituted operands.
def purePrep (types : List Local) (s : Stmt) (env : Env) : Option (Stmt × Env) := do
  match s with
  | .skip => return (.skip, env)
  | .assign n e =>
    if !n.startsWith "$" then none else
      return (.skip, (n, subst env e) :: env.filter (fun d => d.1 != n))
  | .guard e site code => return (.guard (subst env e) site code, env)
  | .fact f => return (.fact { f with proposition := subst env f.proposition }, env)
  | .invariant c => return (.invariant { c with proposition := subst env c.proposition }, env)
  | .seq a b =>
    let (a, env) ← purePrep types a env
    let (b, env) ← purePrep types b env
    return (.seq a b, env)
  | .ite p c y n =>
    let (p, env) ← purePrep types p env
    let c := subst env c
    let (y, ye) ← purePrep types y env
    let (n, ne) ← purePrep types n env
    let merged := ye.filterMap fun (key, a) => do
      let b ← ne.lookup key
      if same a b then some (key, a)
      else if (types.find? (·.name == key)).any (·.ty == .bool) then some (key, mux c a b)
      else none
    return (.ite p c y n, merged)
  | _ => none

-- The symbolic preparation contains only checks. Express their branch paths
-- in the propositions so the compiler need not execute empty branch trees.
def gateChecks (path : Expr) : Stmt → Stmt
  | .skip => .skip
  | .guard e s c => .guard (.orElse (.boolNot path) e) s c
  | .fact f => .fact { f with proposition := .orElse (.boolNot path) f.proposition }
  | .invariant c => .invariant { c with proposition := .orElse (.boolNot path) c.proposition }
  | .seq a b => .seq (gateChecks path a) (gateChecks path b)
  | .ite p c y n => block [gateChecks path p,
      gateChecks (.andThen path c) y, gateChecks (.andThen path (.boolNot c)) n]
  | s => s

def collapse (types : List Local) : Stmt → Stmt
  | .seq a b => .seq (collapse types a) (collapse types b)
  | .ite p c y n =>
    let (p, c) := match purePrep types p [] with
      | some (checks, env) =>
        let e := subst env c
        if (exprNames e).any ((writes p).contains) then (collapse types p, c)
        else (gateChecks (.lit (.bool true)) checks, e)
      | none => (collapse types p, c)
    .ite p c (collapse types y) (collapse types n)
  | .while p c ann b =>
    let (p, c) := match purePrep types p [] with
      | some (checks, env) =>
        let e := subst env c
        if (exprNames e).any ((writes p).contains) then (collapse types p, c)
        else (gateChecks (.lit (.bool true)) checks, e)
      | none => (collapse types p, c)
    .while p c ann (collapse types b)
  | s => s

-- The original fragment rule, extended to both callers.
def literalDefs : Stmt → List (Name × List (Option Value)) → List (Name × List (Option Value))
  | .assign n e, ds =>
    let v := match e with | .lit v => some v | _ => none
    (n, v :: (ds.lookup n).getD []) :: ds.filter (fun d => d.1 != n)
  | .seq a b, ds => literalDefs b (literalDefs a ds)
  | .ite p _ y n, ds => literalDefs n (literalDefs y (literalDefs p ds))
  | .while p _ _ b, ds => literalDefs b (literalDefs p ds)
  | .load n .., ds | .loadLane n .., ds => (n, [none]) :: ds.filter (fun d => d.1 != n)
  | .call ns .., ds => ns.foldl (fun ds n => (n, [none]) :: ds.filter (fun d => d.1 != n)) ds
  | _, ds => ds

def mapStmt (names buffers : Name → Name) (ex : Expr → Expr) : Stmt → Stmt
  | .assign n e => .assign (names n) (ex e)
  | .seq a b => .seq (mapStmt names buffers ex a) (mapStmt names buffers ex b)
  | .guard e s c => .guard (ex e) s c
  | .fact f => .fact { f with proposition := ex f.proposition }
  | .invariant c => .invariant { c with proposition := ex c.proposition }
  | .checkAccess b i fs w c => .checkAccess (buffers b) (ex i) fs w c
  | .load n b i f c => .load (names n) (buffers b) (ex i) f c
  | .store b i f v c => .store (buffers b) (ex i) f (ex v) c
  | .loadLane n b i c => .loadLane (names n) (buffers b) (ex i) c
  | .storeLane b i v c => .storeLane (buffers b) (ex i) (ex v) c
  | .ite p c y n => .ite (mapStmt names buffers ex p) (ex c)
      (mapStmt names buffers ex y) (mapStmt names buffers ex n)
  | .while p c a b =>
    let clause := fun (c : Clause) => { c with proposition := ex c.proposition }
    .while (mapStmt names buffers ex p) (ex c)
      (LoopAnn.mk a.name (a.invariants.map clause) (ex a.rank) a.site
        (a.rankChecks.map clause) (a.extraRanks.map clause) (a.iterationInvariants.map clause))
      (mapStmt names buffers ex b)
  | .call dst f args site => .call (dst.map names) f (args.map fun arg => match arg with
      | .value e => .value (ex e) | .inout ns => .inout (ns.map names) | .buffer b => .buffer (buffers b)) site
  | .ret es => .ret (es.map ex)
  | s => s

def prune (live : List Name) : Stmt → Stmt
  | .assign n e => if live.contains n then .assign n e else .skip
  | .seq a b => .seq (prune live a) (prune live b)
  | .ite p c y n => .ite (prune live p) c (prune live y) (prune live n)
  | .while p c a b => .while (prune live p) c a (prune live b)
  | s => s

def reads : Stmt → List Name
  | .assign _ e => exprNames e
  | .seq a b => reads a ++ reads b
  | .guard e .. => exprNames e
  | .fact f => exprNames f.proposition
  | .invariant c => exprNames c.proposition
  | .checkAccess _ i .. | .load _ _ i .. | .loadLane _ _ i .. => exprNames i
  | .store _ i _ v _ | .storeLane _ i v _ => exprNames i ++ exprNames v
  | .ite p c y n => reads p ++ exprNames c ++ reads y ++ reads n
  | .while p c a b => reads p ++ exprNames c ++ exprNames a.rank ++ reads b ++
      (a.invariants ++ a.rankChecks ++ a.extraRanks ++ a.iterationInvariants).flatMap (fun c => exprNames c.proposition)
  | .call _ _ args _ => args.flatMap fun arg => match arg with
      | .value e => exprNames e | .inout ns => ns | _ => []
  | .ret es => es.flatMap exprNames
  | _ => []

def compact (fn : Function) : Function := Id.run do
  let mut body := fn.body
  let params := fn.params.flatMap fun p => match p with
    | .value n => [n] | .inout ns => ns | _ => []
  for _ in [:8] do body := prune (reads body ++ params) body
  let needed := reads body ++ writes body ++ params
  return { fn with body, locals := fn.locals.filter (fun d => needed.contains d.name) }

def exprSize : Expr → Nat
  | .unary _ _ a | .boolNot a | .cast _ _ a | .inRange _ a .. => 1 + exprSize a
  | .binary _ _ a b | .andThen a b | .orElse a b | .safe _ _ a b .. => 1 + exprSize a + exprSize b
  | _ => 1

def invalidate (n : Name) (env : Env) : Env :=
  env.filter (fun d => d.1 != n && !(exprNames d.2).contains n)

-- Keep assignments until dead-name removal, so invalidating a symbolic alias
-- falls back to its original snapshot. Calls reset aliases; loops start fresh.
def forwardIR (taken : List Name) (s : Stmt) (env : Env) : Stmt × Env :=
  match s with
  | .assign n e =>
    let e := subst env e
    let env := invalidate n env
    let env := if n.startsWith "$" && !taken.contains n &&
        !(exprNames e).contains n && exprSize e ≤ 40 then (n, e) :: env else env
    (.assign n e, env)
  | .seq a b =>
    let (a, env) := forwardIR taken a env
    let (b, env) := forwardIR taken b env
    (.seq a b, env)
  | .ite p c y n =>
    let (p, env) := forwardIR taken p env
    let c := subst env c
    let (y, ye) := forwardIR taken y env
    let (n, ne) := forwardIR taken n env
    let merged := ye.filter (fun d => (ne.lookup d.1).any (same d.2))
    (.ite p c y n, merged)
  | .while p c a b =>
    let (p, env) := forwardIR taken p []
    let (b, _) := forwardIR taken b env
    (.while p (subst env c) a b, [])
  | .load n b i f c => (.load n b (subst env i) f c, invalidate n env)
  | .call ns f args site =>
    (.call ns f (args.map fun a => match a with | .value e => .value (subst env e) | a => a) site, [])
  | s => (mapStmt id id (subst env) s, env)

def scanLocals (fn : Function) : Function := Id.run do
  let taken := addressTaken fn.body
  let constants := (literalDefs fn.body []).filterMap fun (n, vs) =>
    if n.startsWith "$" && !taken.contains n then
      match vs with | [some v] => some (n, Expr.lit v) | _ => none
    else none
  let body := mapStmt id id (subst constants) fn.body
  let body := prune ((reads body ++ writes body).filter (fun n => !(constants.lookup n).isSome)) body
  let body := (forwardIR taken body []).1
  let fn := compact { fn with body := collapse fn.locals body }
  return compact { fn with body := (forwardIR taken fn.body []).1 }

def emitFlat (fn : Function) : Function :=
  let ntok := loc "s@989.ntok"
  let check := Check.guard ⟨"lexer.lsr", 51, 5, []⟩ "E_INDEX_OUT_OF_RANGE"
  let cast32 := fun n => Expr.cast .w32 .unsigned (loc n)
  let body := block [
    .ite .skip (eq (loc "s@989.nref") (bits .w64 0)) (block [
      .guard (bin .lt ntok (.len "toks")) ⟨"lexer.lsr", 51, 5, []⟩ "E_INDEX_OUT_OF_RANGE",
      .guard (.inRange .unsigned (loc "begin@948") 0 4294967295) ⟨"lexer.lsr", 51, 26, []⟩ "E_UNWRAP_NONE",
      .store "toks" ntok "start" (cast32 "begin@948") check,
      .guard (.inRange .unsigned (loc "end@961") 0 4294967295) ⟨"lexer.lsr", 52, 24, []⟩ "E_UNWRAP_NONE",
      .store "toks" ntok "end" (cast32 "end@961") check,
      .store "toks" ntok "line" (loc "s@989.line") check,
      .guard (.inRange .unsigned (loc "col@972") 0 16777215) ⟨"lexer.lsr", 54, 29, []⟩ "E_OVERFLOW",
      .store "toks" ntok "col_kind" (bin .or (bin .shl (cast32 "col@972") (bits .w64 8)) (loc "kind@937")) check,
      .guard (.safe .add .unsigned ntok (bits .w64 1) 0 9007199254740991) ⟨"lexer.lsr", 55, 5, []⟩ "E_OVERFLOW",
      .assign "s@989.ntok" (bin .add ntok (bits .w64 1))]) .skip,
    .ret []]
  compact { fn with body }

def identTable (fn : Function) : Function :=
  let i := loc "i@857"
  let limit := loc "limit@824"
  let check := Check.guard ⟨"scan.lsr", 41, 28, []⟩ "E_INDEX_OUT_OF_RANGE"
  let step := bin .add i (bits .w64 1)
  let ann : LoopAnn := ⟨"shape_ident", [⟨bin .le i limit, {}⟩], bin .sub limit i, {}, [], [], []⟩
  let body := block [
    .assign "i@857" (loc "start@811"),
    .while .skip (bin .lt i limit) ann (block [
      .load "$shapeByte" "b" i "value" check,
      .load "$shapeClass" "$shapeClassTable" (.cast .w64 .unsigned (loc "$shapeByte")) "value" check,
      .ite .skip (eq (loc "$shapeClass") (bits .w8 0)) (block [
        .ite .skip (eq (loc "$shapeByte") (bits .w8 45)) (block [
          .call ["$shapeNext"] "at" [.buffer "b", .value step] {},
          .load "$shapeClass" "$shapeLetterTable" (.cast .w64 .unsigned (loc "$shapeNext")) "value" check,
          .ite .skip (eq (loc "$shapeClass") (bits .w8 0)) .breakLoop .skip]) .breakLoop]) .skip,
      .assign "i@857" step]),
    .ret [i]]
  compact { fn with body, locals := fn.locals ++
    [⟨"$shapeByte", .int .w8 .unsigned, "$shapeByte"⟩,
     ⟨"$shapeClass", .int .w8 .unsigned, "$shapeClass"⟩,
     ⟨"$shapeNext", .int .w8 .unsigned, "$shapeNext"⟩] }

-- @ref LLP 0002.003#115-for-ccheever — canonical Compatible retains exactly the frozen pools.
def identRange (fn : Function) : Function :=
  let i := loc "i@857"
  let limit := loc "limit@824"
  let byte := loc "$shapeByte"
  let letter := fun b => .orElse
    (.andThen (bin .le (bits .w8 65) b) (bin .le b (bits .w8 90)))
    (.andThen (bin .le (bits .w8 97) b) (bin .le b (bits .w8 122)))
  let word := .orElse (letter byte) (.orElse
    (.andThen (bin .le (bits .w8 48) byte) (bin .le byte (bits .w8 57)))
    (eq byte (bits .w8 95)))
  let check := Check.guard ⟨"scan.lsr", 41, 28, []⟩ "E_INDEX_OUT_OF_RANGE"
  let step := bin .add i (bits .w64 1)
  let ann : LoopAnn := ⟨"shape_ident", [⟨bin .le i limit, {}⟩], bin .sub limit i, {}, [], [], []⟩
  let body := block [
    .assign "i@857" (loc "start@811"),
    .while .skip (bin .lt i limit) ann (block [
      .load "$shapeByte" "b" i "value" check,
      .ite .skip (.boolNot word) (block [
        .ite .skip (eq byte (bits .w8 45)) (block [
          .call ["$shapeNext"] "at" [.buffer "b", .value step] {},
          .ite .skip (.boolNot (letter (loc "$shapeNext"))) .breakLoop .skip]) .breakLoop]) .skip,
      .assign "i@857" step]),
    .ret [i]]
  compact { fn with body, locals := fn.locals ++
    [⟨"$shapeByte", .int .w8 .unsigned, "$shapeByte"⟩,
     ⟨"$shapeNext", .int .w8 .unsigned, "$shapeNext"⟩] }

-- The selected callees have no return inside a loop. Continuation passing
-- removes their function returns without changing the caller's loop exits.
def returnsTo (dst : List Name) (s k : Stmt) : Stmt := match s with
  | .ret es => block ((dst.zip es).map fun (n, e) => .assign n e)
  | .seq a b => returnsTo dst a (returnsTo dst b k)
  | .ite p c y n => .ite p c (returnsTo dst y k) (returnsTo dst n k)
  | s => .seq s k
termination_by structural s

def renameExpr (names buffers : Name → Name) : Expr → Expr
  | .len n => .len (buffers n)
  | .local n => .local (names n)
  | .unary o s a => .unary o s (renameExpr names buffers a)
  | .binary o s a b => .binary o s (renameExpr names buffers a) (renameExpr names buffers b)
  | .andThen a b => .andThen (renameExpr names buffers a) (renameExpr names buffers b)
  | .orElse a b => .orElse (renameExpr names buffers a) (renameExpr names buffers b)
  | .boolNot a => .boolNot (renameExpr names buffers a)
  | .cast w s a => .cast w s (renameExpr names buffers a)
  | .inRange s a lo hi => .inRange s (renameExpr names buffers a) lo hi
  | .safe o s a b lo hi => .safe o s (renameExpr names buffers a) (renameExpr names buffers b) lo hi
  | e => e

def inlineBody (functions : List Function) : Stmt → Stmt
  | .seq a b => .seq (inlineBody functions a) (inlineBody functions b)
  | .ite p c y n => .ite (inlineBody functions p) c (inlineBody functions y) (inlineBody functions n)
  | .while p c a b => .while (inlineBody functions p) c a (inlineBody functions b)
  | .call dst f args site =>
    if ["emit", "ident_end", "punct"].contains f then
      match functions.find? (·.name == f) with
      | none => .call dst f args site
      | some fn => Id.run do
        let pref := fun n => s!"$inl/{f}/{n}"
        let mut aliases := []
        let mut buffers := []
        let mut setup := []
        for (p, a) in fn.params.zip args do
          match p, a with
          | .value n, .value e => setup := setup ++ [.assign (pref n) e]
          | .inout ns, .inout actual => aliases := aliases ++ ns.zip actual
          | .buffer b, .buffer actual => buffers := buffers ++ [(b.name, actual)]
          | _, _ => setup := setup ++ [.guard (.lit (.bool false)) site "bad inline argument"]
        let names := fun n => (aliases.lookup n).getD (pref n)
        let bufs := fun n => (buffers.lookup n).getD n
        let body := mapStmt names bufs (renameExpr names bufs) fn.body
        return block (setup ++ [returnsTo dst body .skip])
    else .call dst f args site
  | s => s

def inlineFn (functions : List Function) (fn : Function) : Function :=
  let extra := functions.filter (fun f => ["emit", "ident_end", "punct"].contains f.name) |>.flatMap fun f =>
    f.locals.filterMap fun d => if inoutFormal f d.name then none else
      some { d with name := s!"$inl/{f.name}/{d.name}", root := s!"$inl/{f.name}/{d.root}" }
  compact { fn with locals := fn.locals ++ extra, body := inlineBody functions fn.body }

def shape (mode : String) : Program := Id.run do
  let composed := mode.startsWith "all"
  let ranges := mode == "all-no-inline-range"
  let mut functions := lexerS3.functions.map fun fn =>
    if (mode == "emit-flat" || composed) && fn.name == "emit" then emitFlat fn
    else if (mode == "ident-table" || composed) && fn.name == "ident_end" then
      if ranges then identRange fn else identTable fn
    else fn
  if mode == "scan-locals" || composed then
    functions := functions.map fun fn => if ["scan_line", "lex_spans"].contains fn.name then scanLocals fn else fn
  if mode == "inline" || mode == "all" then
    functions := functions.map fun fn => if ["scan_line", "lex_spans"].contains fn.name then inlineFn functions fn else fn
  if composed then
    functions := functions.map fun fn => if ["scan_line", "lex_spans"].contains fn.name then scanLocals fn else fn
  let letter := fun n => (65 ≤ n && n ≤ 90) || (97 ≤ n && n ≤ 122)
  let constants := if (mode == "ident-table" || composed) && !ranges then lexerS3.constants ++
    [⟨"$shapeClassTable", (List.range 256).map (fun n => if letter n || (48 ≤ n && n ≤ 57) || n == 95 then 1 else 0), 1⟩,
     ⟨"$shapeLetterTable", (List.range 256).map (fun n => if letter n then 1 else 0), 1⟩]
    else lexerS3.constants
  let p := { lexerS3 with functions, constants }
  -- Canonical entries allocate F's frame; unused tail bytes need no emitted padding.
  return { p with entry := { p.entry with frameBytes :=
    if ranges then lexerS3.entry.frameBytes else frameBytes (plan p) + 16 } }

def exportShape (mode : String) (p : Program) : IO Unit := do
  match p.validate with
  | .error e => throw (IO.userError s!"invalid {mode}: {e}")
  | .ok () => IO.eprintln s!"{mode}: Program.validate PASS"
  let image ← match compiler.compile p with
    | .error e => throw (IO.userError s!"compile {mode}: {repr e}")
    | .ok x => pure x
  let symbolic ← match lowerProgram p (plan p) with
    | .ok x => pure x | .error e => throw (IO.userError (reprStr e))
  let labels ← match gatherLabels symbolic.items 0 {} with
    | .ok (ls, _) => pure ls | .error e => throw (IO.userError (reprStr e))
  let mut entries := []
  let mut frames := []
  for f in (plan p).frames do
    let off ← match labelOffset labels (functionLabel f.function) with
      | .ok n => pure n | .error e => throw (IO.userError (reprStr e))
    entries := (off, f.function) :: entries
    let homes := f.homes.map fun h => Lean.Json.mkObj [
      ("name", Lean.toJson h.name), ("offset", Lean.toJson (f.offset+h.offset)),
      ("width", Lean.toJson (match h.ty with | .bool => 1 | .int w .. => w.bits/8 | _ => 16)),
      ("indirect", Lean.toJson h.indirect), ("reg", Lean.toJson (h.register.map (·.val)))]
    frames := frames ++ [Lean.Json.mkObj [
      ("name", Lean.toJson f.function), ("start", Lean.toJson off), ("frame", Lean.toJson f.offset),
      ("bytes", Lean.toJson f.bytes), ("link", Lean.toJson (f.offset+f.savedLink)),
      ("results", Lean.toJson (f.results.map (f.offset+·))),
      ("temporaries", Lean.toJson (f.temporaries.map (f.offset+·))), ("homes", Lean.toJson homes)]]
  let mut asm := ".text\n.p2align 2\n.globl _experiment_image\n_experiment_image:\n"
  for (w, i) in image.words.zipIdx do
    for (off, name) in entries do
      if off == 4*i then asm := asm ++ s!".globl _ir_{name}\n_ir_{name}:\n"
    if i == image.codeWords then asm := asm ++ ".globl _experiment_code_end\n_experiment_code_end:\n"
    asm := asm ++ s!".long {w.toNat}\n"
  asm := asm ++ ".globl _experiment_image_end\n_experiment_image_end:\n"
  let stem := s!"../showcase/lexer/arm-d/experiments/raw/shape-{mode}-base"
  IO.FS.writeFile s!"{stem}.s" asm
  IO.FS.writeFile s!"{stem}.json" (Lean.Json.mkObj [
    ("frameBytes", Lean.toJson p.entry.frameBytes), ("codeWords", Lean.toJson image.codeWords),
    ("frames", Lean.toJson frames), ("locals", Lean.toJson (p.functions.map fun f => Lean.Json.mkObj [
      ("function", Lean.toJson f.name), ("locals", Lean.toJson f.locals.length)]))]).pretty
  IO.FS.writeFile s!"{stem}.ir.txt" (reprStr p)
  IO.eprintln s!"{mode}: {image.codeWords} code words, {p.entry.frameBytes} private bytes"

def main (args : List String) : IO Unit := do
  for mode in (if args.isEmpty then ["emit-flat", "ident-table", "inline", "scan-locals", "all", "all-no-inline"] else args) do
    unless ["emit-flat", "ident-table", "inline", "scan-locals", "all", "all-no-inline",
      "all-no-inline-range"].contains mode do
      throw (IO.userError s!"unknown shape: {mode}")
    exportShape mode (shape mode)
