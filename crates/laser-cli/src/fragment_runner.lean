-- Runner template included after imports and input constants.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — host setup supplies bytes/storage only
open Lean

def num (n : Nat) : Lean.Json := toJson n
-- @ref LLP 0002.003#4-sequence-gates-and-cost — failures retain their diagnostic class and source site
-- Outcomes without a Site in the semantics explicitly report null.
def siteJson (site : Site) : Lean.Json := Lean.Json.mkObj
  [("file", toJson site.file), ("line", num site.line), ("column", num site.column),
   ("inlineFrames", toJson site.inlineFrames)]

def failure (index : Nat) (kind code message : String) (site : Option Site := none) : Lean.Json :=
  Lean.Json.mkObj [("index", num index), ("status", toJson "failure"),
    ("kind", toJson kind), ("code", toJson code), ("message", toJson message),
    ("site", site.map siteJson |>.getD .null)]

def outcomeFailure (index : Nat) (outcome : Outcome) : Lean.Json :=
  match outcome with
  | .guardFailure site code => failure index "guardFailure" code "guard failed" site
  | .annotationFailure kind site =>
    let code := match kind with
      | .fact => "fact" | .invariant => "invariant" | .rank => "rank" | .decrease => "decrease"
    failure index "annotationFailure" code "annotation failed" site
  | .exhausted => failure index "exhausted" "" "IR fuel exhausted"
  | .malformed message => failure index "malformed" "" message
  | .normal => failure index "normal" "" "entry did not return an observation"
  | .returned _ => failure index "observationFailure" "" "invalid or uninitialized observation"

-- entryStart/startChecked may also reject host bindings after validation.
def startFailure (index : Nat) (p : Program) (message : String) : Lean.Json :=
  let kind := match p.validate with | .error _ => "validateError" | .ok () => "setupError"
  failure index kind "" message

def setup (src : List Nat) : Except String (EntryInput × Config) := do
  let p := LaserFragment.program
  let n := src.length
  if n > p.entry.maxInput then throw "input exceeds lexer-v1 bound"
  let cap := 2*n+1
  let bBase := 4096
  let tBase := ((bBase+n+64+15)/16)*16
  let rBase := tBase + cap*16
  let lBase := ((rBase+20*12+7)/8)*8
  let cBase := lBase+2*5793*16
  let source := (src ++ List.replicate 64 10).toArray
  let pools := p.constants.toArray
  let a : EntryInput := {
    source := BitVec.ofNat 64 bBase, tokens := BitVec.ofNat 64 tBase
    refusals := BitVec.ofNat 64 rBase, scratch := BitVec.ofNat 64 lBase
    frames := BitVec.ofNat 64 cBase, n, tokenCapacity := cap
    pools := p.constants.zipIdx.map (fun (pool, i) =>
      ⟨pool.name, BitVec.ofNat 64 (cBase+p.entry.frameBytes+i*4096)⟩) }
  let mem : Mem := fun addr =>
    let offset := addr.toNat
    if bBase ≤ offset && offset < bBase+source.size then BitVec.ofNat 8 source[offset-bBase]!
    else if cBase+p.entry.frameBytes ≤ offset then
      let i := (offset-cBase-p.entry.frameBytes)/4096
      let j := (offset-cBase-p.entry.frameBytes)%4096
      match pools[i]? with | some pool => pool.bytes[j]?.getD 0 | none => 0
    else 0
  pure (a, ← entryStart p a mem)

def observe (index : Nat) (src : List Nat) : Lean.Json := Id.run do
  match setup src with
  | .error message => return startFailure index LaserFragment.program message
  | .ok (entry, config) =>
    let result := run LaserFragment.program (100000 + 50000*(src.length+1)) config
    match observeResult entry result with
    | none => return outcomeFailure index result.outcome
    | some observed =>
      let (tokens, refusals) : List Lean.Json × List Lean.Json := match observed.visible with
        | .tokens ts => (ts.map (fun (t : Validator.Showcase.FragmentV1.Token) => toJson [t.start.toNat, t.finish.toNat, t.line.toNat, t.colKind.toNat]), [])
        | .refusals rs => ([], rs.map (fun (r : Validator.Showcase.FragmentV1.Refusal) => toJson [r.id.toNat, r.line.toNat, r.col.toNat]))
      return Lean.Json.mkObj [("index", num index), ("status", toJson "ok"),
        ("ntok", num observed.ntok), ("nref", num observed.nref), ("consumed", num observed.consumed),
        ("tokens", toJson tokens), ("refusals", toJson refusals)]

-- A source-level directed root, extracted by the same printer and checked by
-- the same static validator. Only the empty borrowed buffer is host setup.
def observeDirected (index : Nat) : Lean.Json :=
  let p := DirectedFragment.program
  match startChecked p [] [⟨"bytes", "bytes", .source, 4096, 0, "u8", false⟩]
      (fun _ => 0) (fun _ => false) with
  | .error message => startFailure index p message
  | .ok c =>
    let result := run p 100000 c
    if result.outcome == .returned [] then
      Lean.Json.mkObj [("index", num index), ("status", toJson "ok")]
    else outcomeFailure index result.outcome
