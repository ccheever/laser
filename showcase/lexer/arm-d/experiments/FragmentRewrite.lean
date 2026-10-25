import Validator.Lower.FragmentV1Alloc.Compiler
import Validator.Showcase.LexerS3

/-!
Unverified fragment candidate: propagate literal-only temporary definitions in
the hottest function. This file is outside the audited compiler source roots.
It creates data only, never a proof or a receipt.
-- @ref LLP 0002.003#115-for-ccheever — every future theorem must refine the frozen S2 root.
-/
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

abbrev Definitions := List (Name × List (Option Value))

def record (defs : Definitions) (name : Name) (value : Option Value) : Definitions :=
  match defs.lookup name with
  | none => (name, [value]) :: defs
  | some values => (name, value :: values) :: defs.filter (fun d => d.1 != name)

def definitions (stmt : Stmt) (defs : Definitions) : Definitions :=
  match stmt with
  | .assign n e => record defs n (match e with | .lit v => some v | _ => none)
  | .load n .. | .loadLane n .. => record defs n none
  | .call dst .. => dst.foldl (fun ds n => record ds n none) defs
  | .seq a b => definitions b (definitions a defs)
  | .ite p _ y n => definitions n (definitions y (definitions p defs))
  | .while p _ _ b => definitions b (definitions p defs)
  | _ => defs

def substitute (constants : List (Name × Value)) (e : Expr) : Expr := match e with
  | .local n => match constants.lookup n with | some v => .lit v | none => .local n
  | .unary op s a => .unary op s (substitute constants a)
  | .binary op s a b => .binary op s (substitute constants a) (substitute constants b)
  | .andThen a b => match substitute constants a with
    | .lit (.bool true) => substitute constants b
    | a => .andThen a (substitute constants b)
  | .orElse a b => match substitute constants a with
    | .lit (.bool false) => substitute constants b
    | a => .orElse a (substitute constants b)
  | .boolNot a => .boolNot (substitute constants a)
  | .cast w s a => .cast w s (substitute constants a)
  | .inRange s a lo hi =>
    if (constants.lookup "S4:erase-ranges").isSome then .lit (.bool true)
    else .inRange s (substitute constants a) lo hi
  | .safe op s a b lo hi => .safe op s (substitute constants a) (substitute constants b) lo hi
  | e => e
termination_by structural e

def rewrite (constants : List (Name × Value)) : Stmt → Stmt
  | .assign n e => if (constants.lookup n).isSome then .skip else .assign n (substitute constants e)
  | .seq a b => .seq (rewrite constants a) (rewrite constants b)
  | .guard e site code => .guard (substitute constants e) site code
  | .fact f => .fact { f with proposition := substitute constants f.proposition }
  | .invariant c => .invariant { c with proposition := substitute constants c.proposition }
  | .checkAccess b i fields w c => .checkAccess b (substitute constants i) fields w c
  | .load n b i f c => .load n b (substitute constants i) f c
  | .store b i f v c => .store b (substitute constants i) f (substitute constants v) c
  | .loadLane n b i c => .loadLane n b (substitute constants i) c
  | .storeLane b i v c => .storeLane b (substitute constants i) (substitute constants v) c
  | .ite p c y n => .ite (rewrite constants p) (substitute constants c) (rewrite constants y) (rewrite constants n)
  | .while p c a b =>
    let clause := fun (c : Clause) => { c with proposition := substitute constants c.proposition }
    let ann := LoopAnn.mk a.name (a.invariants.map clause)
      (substitute constants a.rank) a.site (a.rankChecks.map clause)
      (a.extraRanks.map clause) (a.iterationInvariants.map clause)
    .while (rewrite constants p) (substitute constants c) ann (rewrite constants b)
  | .call dst f args site => .call dst f (args.map fun arg => match arg with
      | .value e => .value (substitute constants e) | arg => arg) site
  | .ret es => .ret (es.map (substitute constants))
  | s => s

def candidate (ranges : Bool) : IO Program := do
  let mut functions := []
  for fn in lexerS3.functions do
    if fn.name == "scan_line" || (ranges && fn.name == "emit") then
      let taken := addressTaken fn.body
      let constants := if ranges then [("S4:erase-ranges", Value.bool true)] else
        (definitions fn.body []).filterMap fun (name, values) =>
        if name.startsWith "$" && !taken.contains name then
          match values with | [some v] => some (name, v) | _ => none
        else none
      IO.eprintln s!"{fn.name}: {constants.length} substitutions; range removal={ranges}"
      functions := functions ++ [{ fn with body := rewrite constants fn.body }]
    else functions := functions ++ [fn]
  return { lexerS3 with functions }

def main (args : List String) : IO Unit := do
  let mode := args.headD "fragment"
  unless mode == "fragment" || mode == "ranges" do
    throw (IO.userError "expected fragment or ranges")
  let p ← candidate (mode == "ranges")
  match p.validate with
  | .error e => throw (IO.userError s!"candidate invalid: {e}")
  | .ok () => IO.eprintln "fragment candidate validates"
  let image ← match compiler.compile p with
    | .error e => throw (IO.userError s!"candidate compilation failed: {repr e}")
    | .ok image => pure image
  let mut asm := ".text\n.p2align 2\n.globl _experiment_image\n_experiment_image:\n"
  let symbolic ← match lowerProgram p (plan p) with
    | .ok s => pure s | .error e => throw (IO.userError (reprStr e))
  let labels ← match gatherLabels symbolic.items 0 {} with
    | .ok (ls, _) => pure ls | .error e => throw (IO.userError (reprStr e))
  let mut entries := []
  for fn in p.functions do
    match labelOffset labels (functionLabel fn.name) with
    | .ok offset => entries := (offset, fn.name) :: entries
    | .error e => throw (IO.userError (reprStr e))
  for (w, i) in image.words.zipIdx do
    for (offset, name) in entries do
      if offset == 4*i then asm := asm ++ s!".globl _ir_{name}\n_ir_{name}:\n"
    if i == image.codeWords then
      asm := asm ++ ".globl _experiment_code_end\n_experiment_code_end:\n"
    asm := asm ++ s!".long {w.toNat}\n"
  asm := asm ++ ".globl _experiment_image_end\n_experiment_image_end:\n"
  IO.FS.writeFile s!"../showcase/lexer/arm-d/experiments/raw/{mode}.s" asm
  IO.eprintln s!"UNVERIFIED fragment image: {image.words.length} words; no receipt produced"
