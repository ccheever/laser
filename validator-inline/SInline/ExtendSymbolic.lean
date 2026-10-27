import SInline.ExtendLocals
import Validator.Showcase.FragmentV1Rules.ControlRead

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — transfer successful primitive certificates under added private declarations in the symbolic call interpreter.
namespace SInline.ExtendSymbolic
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem control (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (atom targetAtom : Symbolic.Env → Stmt → EvalM (Symbolic.Env × Flow))
    (atoms : ∀ env stmt, Sound (atom env stmt) (targetAtom env stmt))
    (readonly : List Name) (lengths : Name → EvalM Value) (stmt : Stmt)
    (env env' : Symbolic.Env) (out : Flow)
    (run : execControl atom locals readonly lengths env stmt = .ok (env',out)) :
    execControl targetAtom targetLocals readonly lengths env stmt = .ok (env',out) := by
  induction stmt generalizing env env' out with
  | assign n e =>
    obtain ⟨value,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨decl,found,step2⟩ := bind_ok.mp step1
    have found' : locals.find? (·.name == n) = some decl := by
      cases actual : locals.find? (·.name == n) <;> simp_all [Option.toExcept]
    obtain ⟨target,targetFound,ty⟩ := declarations n decl found'
    simpa only [execControl,evaluated,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step2
  | seq left right ihl ihr =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihl env middle exit_ first
    simp only [execControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | normal => exact ihr middle env' out step1
    | returned vs | breakLoop | continueLoop => exact step1
  | ite prep cond yes no ihp ihy ihn =>
    obtain ⟨⟨middle,exit_⟩,first,step1⟩ := bind_ok.mp run
    have first' := ihp env middle exit_ first
    simp only [execControl,first',Bind.bind,Except.bind]
    cases exit_ with
    | returned vs | breakLoop | continueLoop => contradiction
    | normal =>
      obtain ⟨value,evaluated,step2⟩ := bind_ok.mp step1
      obtain ⟨flag,tested,step3⟩ := bind_ok.mp step2
      simp only [evaluated,tested,Bind.bind,Except.bind]
      cases flag
      · exact ihn middle env' out step3
      · exact ihy middle env' out step3
  | skip | guard e site code | fact f | invariant c | ret es | breakLoop | continueLoop => exact run
  | _ => exact atoms _ _ _ run

theorem readAtom (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (fetch : Fetch) (env : Symbolic.Env) (stmt : Stmt) :
    Sound (controlReadAtom locals readonly lengths fetch env stmt)
      (controlReadAtom targetLocals readonly lengths fetch env stmt) := by
  intro result run
  cases stmt with
  | load dst buf idx field check =>
    obtain ⟨index,evaluated,step1⟩ := bind_ok.mp run
    obtain ⟨i,natural,step2⟩ := bind_ok.mp step1
    obtain ⟨value,fetched,step3⟩ := bind_ok.mp step2
    obtain ⟨decl,found,step4⟩ := bind_ok.mp step3
    have found' : locals.find? (·.name == dst) = some decl := by
      cases actual : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
    obtain ⟨target,targetFound,ty⟩ := declarations dst decl found'
    simpa only [controlReadAtom,evaluated,natural,fetched,targetFound,ty,Option.toExcept,Bind.bind,Except.bind] using step4
  | _ => exact run

theorem read (locals targetLocals : List Local) (declarations : ExtendLocals.Declarations locals targetLocals)
    (readonly : List Name) (lengths : Name → EvalM Value) (fetch : Fetch) (stmt : Stmt)
    (env env' : Symbolic.Env) (out : Flow)
    (run : execControl (controlReadAtom locals readonly lengths fetch) locals readonly lengths env stmt = .ok (env',out)) :
    execControl (controlReadAtom targetLocals readonly lengths fetch) targetLocals readonly lengths env stmt = .ok (env',out) :=
  control locals targetLocals declarations _ _ (readAtom locals targetLocals declarations readonly lengths fetch)
    readonly lengths stmt env env' out run

#print axioms control
#print axioms read
end SInline.ExtendSymbolic
