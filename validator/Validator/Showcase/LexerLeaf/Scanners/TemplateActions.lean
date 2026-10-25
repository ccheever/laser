import Validator.Showcase.LexerLeaf.Scanners.TemplateRelation
import Validator.Showcase.LexerLeaf.Scanners.TemplateLengths
import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteLoop
import Validator.Showcase.FragmentV1Rules.TrackedControlEval

/-!
[inferred] A finite decoder makes the template's non-scalar steps explicit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — symbolic certificates retain every call and memory action.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

inductive TemplateAction where
  | frame (index depth : Name) (site : Site)
  | at (arg dst : Name) (site : Site)
  | source (dst : Name) (index : Expr) (check : Check)
  | depth (dst : Name) (index : Expr) (check : Check)
  | store (index value : Expr) (check : Check)
  | checkIndex (index : Expr) (check : Check)
  | quote

def TemplateAction.stmt : TemplateAction → Stmt
  | .frame index depthArg site => .call [] "frame" [.buffer "toks",.value (.local index),.value (.local depthArg)] site
  | .at arg dst site => .call [dst] "at" [.buffer "b",.value (.local arg)] site
  | .source dst index check => .load dst "b" index "value" check
  | .depth dst index check => .load dst "toks" index "start" check
  | .store index value check => .store "toks" index "start" value check
  | .checkIndex index check => .checkAccess "toks" index ["start"] true check
  | .quote => templateQuoteLoopCode

def templateActions : List TemplateAction :=
  [.frame "$callArgument1" "$callArgument2" ⟨"scan.lsr",60,3,[]⟩,
   .at "$callArgument38" "$callResult39" ⟨"scan.lsr",75,28,[]⟩,
   .frame "$callArgument44" "$callArgument45" ⟨"scan.lsr",76,9,[]⟩,
   .frame "$callArgument78" "$callArgument79" ⟨"scan.lsr",90,9,[]⟩,
   .source "$loadField9" (.local "$index8") (.guard ⟨"scan.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE"),
   .depth "$loadField20" (.local "$index19") (.guard ⟨"scan.lsr",68,17,[]⟩ "E_INDEX_OUT_OF_RANGE"),
   .checkIndex (.local "$index56") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE"),
   .store (.local "$index56") (.local "$assignmentRhs59") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE"),
   .checkIndex (.local "$index70") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE"),
   .store (.local "$index70") (.local "$assignmentRhs73") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE"),
   .quote]

noncomputable def templateDecode (stmt : Stmt) : Option TemplateAction := by
  classical
  exact templateActions.find? (fun action => decide (action.stmt = stmt))

theorem template_decode_some (h : templateDecode stmt = some action) : action.stmt = stmt := by
  classical
  exact of_decide_eq_true (@List.find?_some TemplateAction (fun action => decide (action.stmt = stmt)) action templateActions h)

def templatePut (env : Env) (dst : Name) (value : Value) : EvalM Env := do
  let decl ← (LaserFragment.fn_947.locals.find? (·.name == dst)).toExcept "unknown template destination"
  if dst ∈ templateProtected then throw "protected template destination"
  else if decl.ty.accepts value then pure ((dst,value)::env)
  else throw "template destination type"

def templateRead64 (env : Env) (name : Name) : EvalM (BitVec 64) := do
  match ← Symbolic.read env name with
  | .bits .w64 v => pure v
  | _ => throw "expected template size"

def templateRead32 (env : Env) (name : Name) : EvalM (BitVec 32) := do
  match ← Symbolic.read env name with
  | .bits .w32 v => pure v
  | _ => throw "expected template depth"

def templateActionExec (a : EntryInput) (snapshot : Mem) (start limit scratch slots : Nat)
    (env : Env × Depths) : TemplateAction → EvalM ((Env × Depths) × Flow)
  | .frame index depthArg _ => do
    let i ← templateRead64 env.1 index
    let d ← templateRead32 env.1 depthArg
    if scratch ≤ i.toNat ∧ i.toNat < scratch+slots then
      pure ((env.1,setDepth env.2 (i.toNat-scratch) d),.normal)
    else throw "frame outside template tail"
  | .at arg dst _ => do
    let i ← templateRead64 env.1 arg
    let value := u8 (if i.toNat < a.n+64 then byteAt a snapshot i.toNat else 0)
    let decl ← (LaserFragment.fn_947.locals.find? (·.name == dst)).toExcept "at destination"
    if decl.ty = .int .w8 .unsigned .machine then
      let env' ← templatePut env.1 dst value
      pure ((env',env.2),.normal)
    else throw "at destination type"
  | .source dst index _ => do
    let i ← (← Symbolic.eval env.1 (templateLengths a) index).asNat
    if i < a.n+64 then
      let env' ← templatePut env.1 dst (u8 (byteAt a snapshot i))
      pure ((env',env.2),.normal)
    else throw "template source bounds"
  | .depth dst index _ => do
    let i ← (← Symbolic.eval env.1 (templateLengths a) index).asNat
    if scratch ≤ i ∧ i < scratch+slots then
      let depth ← (env.2 (i-scratch)).toExcept "uninitialized template frame"
      let env' ← templatePut env.1 dst (.bits .w32 depth)
      pure ((env',env.2),.normal)
    else throw "template depth bounds"
  | .store index value _ => do
    let i ← (← Symbolic.eval env.1 (templateLengths a) index).asNat
    let d ← match ← Symbolic.eval env.1 (templateLengths a) value with
      | .bits .w32 d => pure d
      | _ => throw "template store type"
    if scratch ≤ i ∧ i < scratch+slots then
      let _ ← (env.2 (i-scratch)).toExcept "uninitialized template store"
      pure ((env.1,setDepth env.2 (i-scratch) d),.normal)
    else throw "template store bounds"
  | .checkIndex index _ => do
    let i ← (← Symbolic.eval env.1 (templateLengths a) index).asNat
    if scratch ≤ i ∧ i < scratch+slots then pure (env,.normal)
    else throw "template check bounds"
  | .quote => do
    let first ← templateRead64 env.1 "i@1597"
    let frames ← templateRead64 env.1 "frames@1544"
    let s ← templateRead64 env.1 "start@1450"
    let l ← templateRead64 env.1 "limit@1463"
    let sc ← templateRead64 env.1 "scratch@1476"
    if s.toNat = start ∧ l.toNat = limit ∧ sc.toNat = scratch ∧ first.toNat ≤ limit+1 then
      pure ((quoteEnv start limit scratch frames.toNat (quoteEnd a snapshot limit first.toNat),env.2),.normal)
    else throw "quote inputs"

noncomputable def templateAtom (a : EntryInput) (snapshot : Mem) (start limit scratch slots : Nat)
    (env : Env × Depths) (stmt : Stmt) : EvalM ((Env × Depths) × Flow) := do
  let action ← (templateDecode stmt).toExcept "unknown template atom"
  templateActionExec a snapshot start limit scratch slots env action

noncomputable def templateExec (a : EntryInput) (snapshot : Mem) (start limit scratch slots : Nat)
    (env : Env × Depths) (stmt : Stmt) :=
  execTrackedControl (templateAtom a snapshot start limit scratch slots)
    LaserFragment.fn_947.locals templateProtected (templateLengths a) env stmt

end Validator.Showcase.FragmentV1.Lexer.Scanners
