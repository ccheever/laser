-- Minimal canonical S-expression parser & Lean-term emitter for `.lsrw v1` witnesses (`LLP 0018.000 §1.3`).
-- Zero `@[extern]`/`@[implemented_by]`. Emits the EXACT parsed `ModIr` & `ModWitness` as a
-- kernel-checked `--kernel-replay` Lean theorem (`by decide`, NEVER `native_decide`!).
--
-- @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — Parser.lean

import LaserCheck.Syntax
import LaserCheck.Checker

namespace LaserCheck

inductive SExp where
  | atom (s : String)
  | list (xs : List SExp)
  deriving Repr, BEq

/-- Tokenize an S-expression string into `(`, `)`, quoted strings, and bare atoms. -/
def tokenize (input : String) : List String :=
  let rec go (cs : List Char) (cur : List Char) (inStr : Bool) (acc : List String) : List String :=
    match cs with
    | [] =>
        let acc' := if cur.isEmpty then acc else String.ofList cur.reverse :: acc
        acc'.reverse
    | c :: rest =>
        if inStr then
          if c == '"' then
            go rest [] false (String.ofList cur.reverse :: acc)
          else
            go rest (c :: cur) true acc
        else if c == '"' then
          let acc' := if cur.isEmpty then acc else String.ofList cur.reverse :: acc
          go rest [] true acc'
        else if c == '(' || c == ')' then
          let acc' := if cur.isEmpty then acc else String.ofList cur.reverse :: acc
          go rest [] false (String.singleton c :: acc')
        else if c == ' ' || c == '\n' || c == '\r' || c == '\t' then
          let acc' := if cur.isEmpty then acc else String.ofList cur.reverse :: acc
          go rest [] false acc'
        else
          go rest (c :: cur) false acc
  go input.toList [] false []

/-- Fuel-bounded recursive-descent S-expression parser (zero `partial`). -/
def parseSExpAux (fuel : Nat) (toks : List String) : Option (SExp × List String) :=
  match fuel with
  | 0 => none
  | fuel' + 1 =>
      match toks with
      | [] => none
      | "(" :: rest =>
          let rec parseList (k : Nat) (ts : List String) (acc : List SExp) : Option (List SExp × List String) :=
            match k with
            | 0 => none
            | k' + 1 =>
                match ts with
                | ")" :: r => some (acc.reverse, r)
                | [] => none
                | _ =>
                    match parseSExpAux fuel' ts with
                    | some (e, ts') => parseList k' ts' (e :: acc)
                    | none => none
          match parseList fuel' rest [] with
          | some (es, r) => some (.list es, r)
          | none => none
      | ")" :: _ => none
      | a :: rest => some (.atom a, rest)

def parseSExp (input : String) : Option SExp :=
  let toks := tokenize input
  match parseSExpAux (toks.length + 16) toks with
  | some (e, []) => some e
  | _ => none

-- @ref LLP 0034.004#single-pass-witness-reading — avoid intermediate character and token lists.
-- The equations above define the format. The compiler rewrite below requires
-- equality for every input, including malformed text and trailing tokens.
namespace WitnessReader

-- Each open list stores its children in reverse order. Only the outermost
-- expression can reach `done`, and any subsequent token makes the input invalid.
private inductive Context where
  | root
  | frame (rev : List SExp) (outer : Context)

private inductive State where
  | pending (ctx : Context)
  | done (e : SExp)
  | failed

@[inline] private def add : Context → SExp → State
  | .root, e => .done e
  | .frame rev outer, e => .pending (.frame (e :: rev) outer)

@[inline] private def feed : State → String → State
  | .pending ctx, token =>
    if token == "(" then .pending (.frame [] ctx)
    else if token == ")" then
      match ctx with
      | .root => .failed
      | .frame rev outer => add outer (.list rev.reverse)
    else add ctx (.atom token)
  | _, _ => .failed

private def finish : State → Option SExp
  | .done e => some e
  | _ => none

private def read (ts : List String) (s : State) := finish (ts.foldl feed s)

private theorem failed (ts : List String) : read ts .failed = none := by
  induction ts with
  | nil => rfl
  | cons _ _ ih => exact ih

-- Both recursive parsers consume at least one token on success. This keeps
-- the remaining input shorter than both fuel bounds. Processing that prefix
-- must leave exactly the state obtained by adding its value to the parent.
private def ListOk (depth width : Nat) (ts : List String) (acc : List SExp) : Prop :=
  ts.length < depth → ts.length < width →
    match parseSExpAux.parseList depth width ts acc with
    | some (es, rest) =>
      rest.length < ts.length ∧ ∀ ctx, read ts (.pending (.frame acc ctx)) =
        read rest (add ctx (.list es))
    | none => ∀ ctx, read ts (.pending (.frame acc ctx)) = none

-- A closing parenthesis is special. It fails at the root and ends a list
-- inside a frame, so the failure case for a single expression excludes it.
private def ExprOk (depth : Nat) (ts : List String) : Prop :=
  ts.length < depth →
    match parseSExpAux depth ts with
    | some (e, rest) =>
      rest.length < ts.length ∧ ∀ ctx, read ts (.pending ctx) = read rest (add ctx e)
    | none => (∀ rest, ts ≠ ")" :: rest) → ∀ ctx, read ts (.pending ctx) = none

private theorem expr_ok (fuel : Nat) (tokens : List String) : ExprOk fuel tokens := by
  apply parseSExpAux.induct ListOk ExprOk
  · intro _ _ _ _ h; omega
  · intro d acc k rest _ _
    rw [parseSExpAux.parseList]
    exact ⟨by simp, fun _ => rfl⟩
  · intro d acc k _ _
    rw [parseSExpAux.parseList]
    exact fun _ => rfl
  · intro d ts acc k e rest parsed notClose notNil one more hd hk
    specialize one hd
    rw [parsed] at one
    obtain ⟨shorter, same⟩ := one
    specialize more (by omega) (by omega)
    rw [parseSExpAux.parseList.eq_4 _ _ _ _ notClose notNil, parsed]
    dsimp only
    split at more
    · exact ⟨Nat.lt_trans more.1 shorter,
        fun ctx => (same (.frame acc ctx)).trans (more.2 ctx)⟩
    · exact fun ctx => (same (.frame acc ctx)).trans (more ctx)
  · intro d ts acc k parsed notClose notNil one hd _
    specialize one hd
    rw [parsed] at one
    rw [parseSExpAux.parseList.eq_4 _ _ _ _ notClose notNil, parsed]
    dsimp only
    exact fun ctx => one notClose (.frame acc ctx)
  · intro _ h; omega
  · intro d _
    rw [parseSExpAux]
    exact fun _ _ => rfl
  · intro d rest es tail parsed inside hd
    have h : rest.length < d := by simpa using hd
    specialize inside h h
    rw [parsed] at inside
    rw [parseSExpAux, parsed]
    exact ⟨Nat.lt_trans inside.1 (by simp), inside.2⟩
  · intro d rest parsed inside hd
    have h : rest.length < d := by simpa using hd
    specialize inside h h
    rw [parsed] at inside
    rw [parseSExpAux, parsed]
    exact fun _ => inside
  · intro d rest _
    rw [parseSExpAux]
    exact fun h => False.elim (h rest rfl)
  · intro d a rest noOpen noClose _
    rw [parseSExpAux.eq_5 _ _ _ noOpen noClose]
    have h₁ : a ≠ "(" := noOpen
    have h₂ : a ≠ ")" := noClose
    exact ⟨by simp, fun ctx => by simp [read, feed, h₁, h₂]⟩

private theorem parse_ok (ts : List String) :
    read ts (.pending .root) =
      match parseSExpAux (ts.length + 16) ts with
      | some (e, []) => some e
      | _ => none := by
  have h := expr_ok (ts.length + 16) ts (by omega)
  cases parsed : parseSExpAux (ts.length + 16) ts with
  | none =>
    rw [parsed] at h
    by_cases close : ∃ r, ts = ")" :: r
    · obtain ⟨r, rfl⟩ := close
      exact failed r
    · exact h (by simpa using close) .root
  | some pair =>
    obtain ⟨e, rest⟩ := pair
    rw [parsed] at h
    rw [h.2 .root]
    cases rest with
    | nil => rfl
    | cons t ts => exact failed ts

private structure Scan where
  cur : String
  quoted : Bool
  acc : State

@[inline] private def Scan.flush (s : Scan) : State :=
  if s.cur.isEmpty then s.acc else feed s.acc s.cur

-- Quoted tokens still go through feed, even when empty or equal to a
-- parenthesis. At EOF flush has the same behavior as tokenize.go.
@[inline] private def Scan.step (s : Scan) (c : Char) : Scan :=
  if s.quoted then
    if c == '"' then ⟨"", false, feed s.acc s.cur⟩
    else ⟨s.cur.push c, true, s.acc⟩
  else if c == '"' then ⟨"", true, s.flush⟩
  else if c == '(' || c == ')' then ⟨"", false, feed s.flush (if c == '(' then "(" else ")")⟩
  else if c == ' ' || c == '\n' || c == '\r' || c == '\t' then ⟨"", false, s.flush⟩
  else ⟨s.cur.push c, false, s.acc⟩

def scan (input : String) : Option SExp :=
  finish (input.foldl Scan.step ⟨"", false, .pending .root⟩).flush

private theorem scan_push (cur : List Char) (c : Char) :
    (String.ofList cur.reverse).push c = String.ofList (c :: cur).reverse := by
  rw [List.reverse_cons, String.ofList_append, String.push_eq_append]
  rfl

-- Interpret the tokenizer's reversed accumulator as the reader state after
-- exactly those tokens. Only the proof needs this list.
private def stack (acc : List String) := acc.reverse.foldl feed (.pending .root)

private theorem stack_cons (t : String) (acc : List String) :
    stack (t :: acc) = feed (stack acc) t := by
  simp [stack]

private theorem scan_flush (cur : List Char) (q : Bool) (acc : List String) :
    (Scan.mk (String.ofList cur.reverse) q (stack acc)).flush =
      stack (if cur.isEmpty then acc else String.ofList cur.reverse :: acc) := by
  cases cur <;> simp [Scan.flush, String.isEmpty_iff, stack_cons]

private theorem paren (c : Char) (h : (c == '(' || c == ')') = true) :
    (if c == '(' then "(" else ")") = String.singleton c := by
  simp at h
  rcases h with rfl | rfl <;> rfl

private theorem scan_eq (cs cur : List Char) (q : Bool) (acc : List String) :
    (cs.foldl Scan.step ⟨String.ofList cur.reverse, q, stack acc⟩).flush =
      (tokenize.go cs cur q acc).foldl feed (.pending .root) := by
  induction cs generalizing cur q acc with
  | nil =>
    rw [List.foldl_nil, scan_flush, tokenize.go]
    rfl
  | cons c cs ih =>
    rw [List.foldl_cons, tokenize.go]
    simp only [Scan.step, scan_flush, scan_push]
    have fresh (q : Bool) (acc : List String) :
        (cs.foldl Scan.step ⟨"", q, stack acc⟩).flush =
          (tokenize.go cs [] q acc).foldl feed (.pending .root) := ih [] q acc
    split
    · split <;> simp only [← stack_cons, ih, fresh]
    · split
      · simp only [fresh]
      · split
        · rename_i h
          rw [paren c h, ← stack_cons, fresh]
        · split <;> simp only [ih, fresh]

private theorem scan_correct (input : String) : scan input = parseSExp input := by
  rw [scan, String.foldl_eq_foldl_toList]
  exact (congrArg finish (scan_eq input.toList [] false [])).trans (parse_ok (tokenize input))

end WitnessReader
-- Lean uses this proved equality when compiling calls to parseSExp.
@[csimp] theorem parseSExp_eq_scan : parseSExp = WitnessReader.scan :=
  funext fun input => (WitnessReader.scan_correct input).symm

def parseNat : SExp → Option Nat
  | .atom s => s.toNat?
  | _ => none

def parseInt : SExp → Option Int
  | .atom s => s.toInt?
  | _ => none

def parseBool : SExp → Option Bool
  | .atom "true" => some true
  | .atom "false" => some false
  | _ => none

def parseAtom : SExp → Option String
  | .atom s => some s
  | _ => none

def parseScalarTy : SExp → Option ScalarTy
  | .atom "u8" => some .u8
  | .atom "u32" => some .u32
  | .atom "i32" => some .i32
  | .atom "u64" => some .u64
  | .atom "i64" => some .i64
  | _ => none

def parseBinOp : SExp → Option BinOp
  | .atom "add" => some .add | .atom "sub" => some .sub | .atom "mul" => some .mul
  | .atom "div" => some .div | .atom "rem" => some .rem
  | .atom "wadd" => some .wrapAdd | .atom "wsub" => some .wrapSub | .atom "wmul" => some .wrapMul
  | .atom "eq" => some .eq | .atom "ne" => some .ne
  | .atom "lt" => some .lt | .atom "le" => some .le | .atom "gt" => some .gt | .atom "ge" => some .ge
  | .atom "band" => some .band | .atom "bor" => some .bor | .atom "bxor" => some .bxor
  | .atom "shl" => some .shl | .atom "shr" => some .shr
  | _ => none

def parseOptSite : SExp → Option (Option SiteId)
  | .atom "_" => some none
  | s => (parseNat s).map some

def parseLinIneq : SExp → Option LinIneq
  | .list [.atom "le", .list ts, rhsS] => do
      let rhs ← parseInt rhsS
      let terms ← ts.mapM (fun t => match t with
        | .list [vs, cs] => do return (← parseNat vs, ← parseInt cs)
        | _ => none)
      return { terms := terms, rhs := rhs }
  | _ => none

def parseProofCert (fuel : Nat) (s : SExp) : Option ProofCert :=
  match fuel with
  | 0 => none
  | fuel' + 1 =>
      match s with
      | .list [.atom "fcg", .list ms, divS] => do
          let div ← parseNat divS
          let mults ← ms.mapM (fun m => match m with
            | .list [is, ks] => do return (← parseNat is, ← parseNat ks)
            | _ => none)
          return .farkasCG mults div
      | .list [.atom "have", lemS, pfS, restS] => do
          let lem ← parseLinIneq lemS
          let pf ← parseProofCert fuel' pfS
          let rest ← parseProofCert fuel' restS
          return .haveCut lem pf rest
      | .list [.atom "bot", pfS] => do
          let pf ← parseProofCert fuel' pfS
          return .contradiction pf
      | .atom "triv" | .list [.atom "triv"] => some .trivial
      | _ => none

def parseCExpr (fuel : Nat) (s : SExp) : Option CExpr :=
  match fuel with
  | 0 => none
  | fuel' + 1 =>
      match s with
      | .list [.atom "lit", vs, ts] => do return .lit (← parseInt vs) (← parseScalarTy ts)
      | .list [.atom "var", vs, ts] => do return .var (← parseNat vs) (← parseScalarTy ts)
      | .list [.atom "opaque", ts] => do return .opaque (← parseScalarTy ts)
      | .list [.atom "cast", es, ts] => do return .cast (← parseCExpr fuel' es) (← parseScalarTy ts)
      | .list [.atom "neg", ss, es, ts] => do
          return .neg (← parseOptSite ss) (← parseCExpr fuel' es) (← parseScalarTy ts)
      | .list [.atom "bin", ss, ops, ls, rs, ts] => do
          return .bin (← parseOptSite ss) (← parseBinOp ops)
            (← parseCExpr fuel' ls) (← parseCExpr fuel' rs) (← parseScalarTy ts)
      | _ => none

def parseCond (fuel : Nat) (s : SExp) : Option Cond :=
  match fuel with
  | 0 => none
  | fuel' + 1 =>
      match s with
      | .list [.atom "bool", bs] => do return .boolLit (← parseBool bs)
      | .atom "opaque" | .list [.atom "opaque"] => some .opaque
      | .list [.atom "not", cs] => do return .not (← parseCond fuel' cs)
      | .list [.atom "and", a, b] => do return .and (← parseCond fuel' a) (← parseCond fuel' b)
      | .list [.atom "or", a, b] => do return .or (← parseCond fuel' a) (← parseCond fuel' b)
      | .list [.atom "le", l, r] => do return .le (← parseCExpr fuel' l) (← parseCExpr fuel' r)
      | .list [.atom "lt", l, r] => do return .lt (← parseCExpr fuel' l) (← parseCExpr fuel' r)
      | .list [.atom "eq", l, r] => do return .eq (← parseCExpr fuel' l) (← parseCExpr fuel' r)
      | .list [.atom "ne", l, r] => do return .ne (← parseCExpr fuel' l) (← parseCExpr fuel' r)
      | _ => none

def parseCStmt (fuel : Nat) (s : SExp) : Option CStmt :=
  match fuel with
  | 0 => none
  | fuel' + 1 =>
      match s with
      | .list [.atom "assign", ds, ts, rs] => do
          return .assign (← parseNat ds) (← parseScalarTy ts) (← parseCExpr fuel' rs)
      | .list [.atom "chk", ss, is, ws, ls, inclS] => do
          return .checkRange (← parseNat ss) (← parseCExpr fuel' is) (← parseInt ws)
            (← parseNat ls) (← parseBool inclS)
      | .list [.atom "tail", ss, ds, srcS, offS] => do
          return .sliceTail (← parseNat ss) (← parseNat ds) (← parseNat srcS) (← parseCExpr fuel' offS)
      | .list [.atom "take", ss, ds, srcS, lenS] => do
          return .sliceTake (← parseNat ss) (← parseNat ds) (← parseNat srcS) (← parseCExpr fuel' lenS)
      | .list [.atom "flen", ds, ns] => do
          return .fixedLen (← parseNat ds) (← parseInt ns)
      | .list [.atom "havoc", .list vs] => do
          let hv ← vs.mapM (fun h => match h with
            | .list [vS, loS, hiS] => do return (← parseNat vS, ← parseInt loS, ← parseInt hiS)
            | _ => none)
          return .havoc hv
      | .list [.atom "eval", es] => do
          return .evalOnly (← parseCExpr fuel' es)
      | .list [.atom "if", cs, .list tb, .list eb, js] => do
          return .ifElse (← parseCond fuel' cs)
            (← tb.mapM (parseCStmt fuel')) (← eb.mapM (parseCStmt fuel')) (← parseNat js)
      | .list [.atom "for", ivs, ivt, ss, es, hcs, .list bs, ecs] => do
          return .forCounted (← parseNat ivs) (← parseScalarTy ivt)
            (← parseCExpr fuel' ss) (← parseCExpr fuel' es)
            (← parseNat hcs) (← bs.mapM (parseCStmt fuel')) (← parseNat ecs)
      | .list [.atom "while", cs, hcs, .list bs, ecs] => do
          return .whileLoop (← parseCond fuel' cs)
            (← parseNat hcs) (← bs.mapM (parseCStmt fuel')) (← parseNat ecs)
      | .list [.atom "call", ss, cs, .list as, ds, .list hs, pcs] => do
          let dst ← match ds with | .atom "_" => some none | x => (parseNat x).map some
          let havocs ← hs.mapM (fun h => match h with
            | .list [vs, loS, hiS] => do return (← parseNat vs, ← parseInt loS, ← parseInt hiS)
            | _ => none)
          return .call (← parseNat ss) (← parseNat cs) (← as.mapM (parseCExpr fuel')) dst havocs (← parseNat pcs)
      | .list [.atom "ret", vs] => do
          let vo ← match vs with | .atom "_" => some none | x => (parseCExpr fuel' x).map some
          return .ret vo
      | .atom "brk" | .list [.atom "brk"] => some .breakStmt
      | .atom "cont" | .list [.atom "cont"] => some .contStmt
      | _ => none

def parseFnIr (fuel : Nat) : SExp → Option FnIr
  | .list [.atom "fn", ns, ids, .list ps, .list lps, rts, rvs, .list reqs, .list enss, .list bs] => do
      let name ← parseAtom ns
      let id ← parseNat ids
      let params ← ps.mapM (fun p => match p with
        | .list [vs, ts] => do return (← parseNat vs, ← parseScalarTy ts)
        | _ => none)
      let lenParams ← lps.mapM (fun p => match p with
        | .list [vs, ms] => do return (← parseNat vs, ← parseInt ms)
        | _ => none)
      let retTy ← match rts with | .atom "_" => some none | x => (parseScalarTy x).map some
      let resultVar ← match rvs with | .atom "_" => some none | x => (parseNat x).map some
      let requires ← reqs.mapM parseLinIneq
      let ensures ← enss.mapM parseLinIneq
      let body ← bs.mapM (parseCStmt fuel)
      return { name, id, params, lenParams, retTy, resultVar, requires, ensures, body }
  | _ => none

def parseFnWitness (fuel : Nat) : SExp → Option FnWitness
  | .list [.atom "fw", ids, .list cuts, .list scs, .list ccs, .list ecs, .list wcs] => do
      let fnId ← parseNat ids
      let cutpoints ← cuts.mapM (fun c => match c with
        | .list [cids, .list is] => do return (← parseNat cids, ← is.mapM parseLinIneq)
        | _ => none)
      let siteCerts ← scs.mapM (fun sc => match sc with
        | .list [sids, .list cs] => do return (← parseNat sids, ← cs.mapM (parseProofCert fuel))
        | _ => none)
      let cutCerts ← ccs.mapM (fun cc => match cc with
        | .list [cids, es, .list cs] => do return ((← parseNat cids, ← parseNat es), ← cs.mapM (parseProofCert fuel))
        | _ => none)
      let ensCerts ← ecs.mapM (fun ec => match ec with
        | .list [eis, .list cs] => do return (← parseNat eis, ← cs.mapM (parseProofCert fuel))
        | _ => none)
      let wrapCerts ← wcs.mapM (fun wc => match wc with
        | .list [ts, p1, p2] => do return (← parseNat ts, (← parseProofCert fuel p1, ← parseProofCert fuel p2))
        | _ => none)
      return { fnId, cutpoints, siteCerts, cutCerts, ensCerts, wrapCerts }
  | _ => none

def parseLsrw (input : String) : Option (ModIr × ModWitness) := do
  let root ← parseSExp input
  let fuel := input.length + 128
  match root with
  | .list [.atom "lsrw_v1", mnameS, irhS, spechS, .list fnsS, .list fwsS] => do
      let name ← parseAtom mnameS
      let irHash ← parseAtom irhS
      let specHash ← parseAtom spechS
      let functions ← fnsS.mapM (parseFnIr fuel)
      let fnWitnesses ← fwsS.mapM (parseFnWitness fuel)
      return ({ name, functions }, { irHash, specHash, fnWitnesses })
  | _ => none

/-- Render exact kernel-reducible Lean term literals for `ModIr` & `ModWitness` (no `String` parsing
    inside the kernel — pure constructors so `by decide` reduces in milliseconds without `native_decide`!). -/
def emitScalarTy : ScalarTy → String
  | .u8 => ".u8" | .u32 => ".u32" | .i32 => ".i32" | .u64 => ".u64" | .i64 => ".i64"

def emitBinOp : BinOp → String
  | .add => ".add" | .sub => ".sub" | .mul => ".mul" | .div => ".div" | .rem => ".rem"
  | .wrapAdd => ".wrapAdd" | .wrapSub => ".wrapSub" | .wrapMul => ".wrapMul"
  | .eq => ".eq" | .ne => ".ne" | .lt => ".lt" | .le => ".le" | .gt => ".gt" | .ge => ".ge"
  | .band => ".band" | .bor => ".bor" | .bxor => ".bxor" | .shl => ".shl" | .shr => ".shr"

def emitIntLit (z : Int) : String :=
  if z < 0 then s!"({z})" else toString z

def emitList (xs : List String) : String :=
  "[" ++ String.intercalate ", " xs ++ "]"

def emitLinIneq (h : LinIneq) : String :=
  let ts := emitList (h.terms.map (fun (v, c) => s!"({v}, {emitIntLit c})"))
  s!"(\{ terms := {ts}, rhs := {emitIntLit h.rhs} } : LinIneq)"

def emitProofCert : ProofCert → String
  | .farkasCG ms d =>
      let mStr := emitList (ms.map (fun (i, k) => s!"({i}, {k})"))
      s!"(ProofCert.farkasCG {mStr} {d})"
  | .haveCut lem pf rest =>
      s!"(ProofCert.haveCut {emitLinIneq lem} {emitProofCert pf} {emitProofCert rest})"
  | .contradiction pf => s!"(ProofCert.contradiction {emitProofCert pf})"
  | .trivial => "ProofCert.trivial"

def emitOptNat : Option Nat → String
  | none => "none"
  | some n => s!"(some {n})"

def emitCExpr : CExpr → String
  | .lit v ty => s!"(CExpr.lit {emitIntLit v} {emitScalarTy ty})"
  | .var v ty => s!"(CExpr.var {v} {emitScalarTy ty})"
  | .opaque ty => s!"(CExpr.opaque {emitScalarTy ty})"
  | .cast e ty => s!"(CExpr.cast {emitCExpr e} {emitScalarTy ty})"
  | .neg s e ty => s!"(CExpr.neg {emitOptNat s} {emitCExpr e} {emitScalarTy ty})"
  | .bin s op l r ty => s!"(CExpr.bin {emitOptNat s} {emitBinOp op} {emitCExpr l} {emitCExpr r} {emitScalarTy ty})"

def emitCond : Cond → String
  | .boolLit b => s!"(Cond.boolLit {b})"
  | .opaque => "Cond.opaque"
  | .not c => s!"(Cond.not {emitCond c})"
  | .and a b => s!"(Cond.and {emitCond a} {emitCond b})"
  | .or a b => s!"(Cond.or {emitCond a} {emitCond b})"
  | .le l r => s!"(Cond.le {emitCExpr l} {emitCExpr r})"
  | .lt l r => s!"(Cond.lt {emitCExpr l} {emitCExpr r})"
  | .eq l r => s!"(Cond.eq {emitCExpr l} {emitCExpr r})"
  | .ne l r => s!"(Cond.ne {emitCExpr l} {emitCExpr r})"

def emitCStmt : CStmt → String
  | .assign d ty r => s!"(CStmt.assign {d} {emitScalarTy ty} {emitCExpr r})"
  | .checkRange s i w l incl => s!"(CStmt.checkRange {s} {emitCExpr i} {emitIntLit w} {l} {incl})"
  | .sliceTail s d sl o => s!"(CStmt.sliceTail {s} {d} {sl} {emitCExpr o})"
  | .sliceTake s d sl l => s!"(CStmt.sliceTake {s} {d} {sl} {emitCExpr l})"
  | .fixedLen d n => s!"(CStmt.fixedLen {d} {emitIntLit n})"
  | .havoc vs =>
      let vsStr := emitList (vs.map (fun (v, lo, hi) => s!"({v}, {emitIntLit lo}, {emitIntLit hi})"))
      s!"(CStmt.havoc {vsStr})"
  | .evalOnly e => s!"(CStmt.evalOnly {emitCExpr e})"
  | .ifElse c tb eb jc =>
      s!"(CStmt.ifElse {emitCond c} {emitList (tb.map emitCStmt)} {emitList (eb.map emitCStmt)} {jc})"
  | .forCounted iv ty st en hc b ec =>
      s!"(CStmt.forCounted {iv} {emitScalarTy ty} {emitCExpr st} {emitCExpr en} {hc} {emitList (b.map emitCStmt)} {ec})"
  | .whileLoop c hc b ec =>
      s!"(CStmt.whileLoop {emitCond c} {hc} {emitList (b.map emitCStmt)} {ec})"
  | .call s cid as dst hs pc =>
      let hsStr := emitList (hs.map (fun (v, lo, hi) => s!"({v}, {emitIntLit lo}, {emitIntLit hi})"))
      s!"(CStmt.call {s} {cid} {emitList (as.map emitCExpr)} {emitOptNat dst} {hsStr} {pc})"
  | .ret none => "(CStmt.ret none)"
  | .ret (some v) => s!"(CStmt.ret (some {emitCExpr v}))"
  | .breakStmt => "CStmt.breakStmt"
  | .contStmt => "CStmt.contStmt"

def emitFnIr (fn : FnIr) : String :=
  let ps := emitList (fn.params.map (fun (v, ty) => s!"({v}, {emitScalarTy ty})"))
  let lps := emitList (fn.lenParams.map (fun (v, m) => s!"({v}, {emitIntLit m})"))
  let rt := match fn.retTy with | none => "none" | some ty => s!"(some {emitScalarTy ty})"
  let reqs := emitList (fn.requires.map emitLinIneq)
  let enss := emitList (fn.ensures.map emitLinIneq)
  let bs := emitList (fn.body.map emitCStmt)
  s!"\{ name := {repr fn.name}, id := {fn.id}, params := {ps}, lenParams := {lps}, retTy := {rt}, resultVar := {emitOptNat fn.resultVar}, requires := {reqs}, ensures := {enss}, body := {bs} }"

def emitFnWitness (fw : FnWitness) : String :=
  let cuts := emitList (fw.cutpoints.map (fun (cid, is) => s!"({cid}, {emitList (is.map emitLinIneq)})"))
  let scs := emitList (fw.siteCerts.map (fun (sid, cs) => s!"({sid}, {emitList (cs.map emitProofCert)})"))
  let ccs := emitList (fw.cutCerts.map (fun ((cid, e), cs) => s!"(({cid}, {e}), {emitList (cs.map emitProofCert)})"))
  let ecs := emitList (fw.ensCerts.map (fun (ei, cs) => s!"({ei}, {emitList (cs.map emitProofCert)})"))
  let wcs := emitList (fw.wrapCerts.map (fun (t, (p1, p2)) => s!"({t}, ({emitProofCert p1}, {emitProofCert p2}))"))
  s!"\{ fnId := {fw.fnId}, cutpoints := {cuts}, siteCerts := {scs}, cutCerts := {ccs}, ensCerts := {ecs}, wrapCerts := {wcs} }"

/-- Emit a standalone Lean kernel-replay proof file (`by decide`, NEVER `native_decide`!)
    checking the EXACT `ModIr` and `ModWitness` parsed from `.lsrw` (`Fable Pass 2 #4`)! -/
def emitKernelReplayLean (mod : ModIr) (w : ModWitness) (mask : CheckMask) : String :=
  let fnsStr := emitList (mod.functions.map emitFnIr)
  let fwsStr := emitList (w.fnWitnesses.map emitFnWitness)
  let maskStr := toString (repr mask)
  "import LaserCheck\n\n" ++
  "open LaserCheck\n\n" ++
  s!"def checkedMod : ModIr := \{ name := {repr mod.name}, functions := {fnsStr} }\n\n" ++
  s!"def checkedWitness : ModWitness := \{ irHash := {repr w.irHash}, specHash := {repr w.specHash}, fnWitnesses := {fwsStr} }\n\n" ++
  s!"def expectedMask : CheckMask := {maskStr}\n\n" ++
  "theorem kernel_replay_mask_ok : checkModuleMask checkedMod checkedWitness = expectedMask := by decide\n\n" ++
  "#print axioms checkModuleMask_bigstep_sound\n" ++
  "#print axioms kernel_replay_mask_ok\n"

end LaserCheck
