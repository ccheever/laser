import Validator.Showcase.LexerLeaf.Simple.TrimmedFrozen
import Validator.Showcase.FragmentV1Rules.LoopSteps
import Validator.Showcase.FragmentV1Rules.Arithmetic

/-!+[inferred] Named projections of the frozen loop; every reconstruction is
definitional equality. The frozen constructor tree remains authoritative.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — proof decomposition of frozen IR.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic

structure TrimmedParts where
  init : Stmt
  prep : Stmt
  cond : Expr
  ann : LoopAnn
  body : Stmt
  after : Stmt

def trimmedParts : TrimmedParts :=
  match LaserFragment.fn_950.body with
  | .seq init (.seq (.while prep cond ann body) after) => ⟨init,prep,cond,ann,body,after⟩
  | _ => ⟨.skip,.skip,.lit (.bool false),⟨"missing",[],.lit (.bits .w64 0),⟨"",0,0,[]⟩,[],[],[]⟩,.skip,.skip⟩

theorem trimmed_body : LaserFragment.fn_950.body = .seq trimmedParts.init
    (.seq (.while trimmedParts.prep trimmedParts.cond trimmedParts.ann trimmedParts.body)
      trimmedParts.after) := rfl

def trimmedSegments : Stmt × Stmt × Stmt × Stmt :=
  match trimmedParts.body with
  | .seq load (.seq ascii (.seq two (.seq three .breakLoop))) => (load,ascii,two,three)
  | _ => (.skip,.skip,.skip,.skip)

theorem trimmed_segments : trimmedParts.body = .seq trimmedSegments.1
    (.seq trimmedSegments.2.1 (.seq trimmedSegments.2.2.1 (.seq trimmedSegments.2.2.2 .breakLoop))) := rfl

theorem trimmed_init_code : trimmedParts.init = trimmedInitCode := rfl
theorem trimmed_prep_code : trimmedParts.prep = trimmedPrepCode := rfl
theorem trimmed_cond_code : trimmedParts.cond = trimmedCondCode := rfl
theorem trimmed_ann_code : trimmedParts.ann = trimmedAnnCode := rfl
theorem trimmed_load_code : trimmedSegments.1 = trimmedLoadCode := rfl
theorem trimmed_ascii_code : trimmedSegments.2.1 = trimmedAsciiCode := rfl
theorem trimmed_two_code : trimmedSegments.2.2.1 = trimmedTwoCode := rfl
theorem trimmed_three_code : trimmedSegments.2.2.2 = trimmedThreeCode := rfl
theorem trimmed_after_code : trimmedParts.after = trimmedAfterCode := rfl

def trimmedEnv (begin finish cursor : Nat) : Env :=
  [("begin@4967",u64 begin),("finish@4980",u64 finish),("end@5014",u64 cursor)]

def TrimmedChoice (begin cursor : Nat) (env : Env) (flow : Flow) : Prop :=
  (flow = .normal ∧ Symbolic.read env "end@5014" = .ok (u64 cursor)) ∨
  ∃ next, flow = .continueLoop ∧ begin ≤ next ∧ next < cursor ∧
    Symbolic.read env "end@5014" = .ok (u64 next)

def trimmedReadAtom (a : EntryInput) (m : Mem) :=
  controlReadAtom LaserFragment.fn_950.locals ["begin@4967","finish@4980"] (sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)

theorem trimmed_atom_load (a : EntryInput) (m : Mem) (env : Env)
    (dst buf : Name) (idx : Expr) (field : Name) (check : Check) :
    trimmedReadAtom a m env (.load dst buf idx field check) = (do
      let i ← (← Symbolic.eval env (sourceLengths a) idx).asNat
      let v ← byteFetch "b" a.source (a.n+64) m buf i field
      let decl ← (LaserFragment.fn_950.locals.find? (·.name == dst)).toExcept
        "symbolic undeclared load destination"
      if dst ∈ ["begin@4967","finish@4980"] then throw "symbolic load into protected parameter"
      else if decl.ty.accepts v then pure ((dst,v)::env,.normal)
      else throw "symbolic load type mismatch") := rfl

def trimmedExec (a : EntryInput) (m : Mem) (env : Env) (stmt : Stmt) :=
  execControl (trimmedReadAtom a m) LaserFragment.fn_950.locals
    ["begin@4967","finish@4980"] (sourceLengths a) env stmt

theorem trimmed_exec_sound (c : Config)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_950.locals)
    (distinct : CellDistinct c.frame) (source : Source a c)
    (agree : Agrees c.frame c.state env)
    (run : trimmedExec a c.state.mem env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect ["begin@4967","finish@4980"] c.frame c.state t.state ∧
      Agrees t.frame t.state env' ∧ ExitStack flow c t :=
  execControlRead_sound lexerS3 a stmt c shape distinct agree (source_lengths source)
    (source_fetch source) run

end Validator.Showcase.FragmentV1.Lexer.Simple
