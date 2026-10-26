import S4Shape.V2.ScanJoint.State

-- @ref LLP 0002.003#118-s4-the-route — use existing structured execution soundness for finite scalar chunks; every call or memory atom must be handled separately.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def noAtom (_ : Symbolic.Env) (_ : Stmt) : EvalM (Symbolic.Env × Flow) :=
  .error "joint scalar chunk reached a call, loop or memory atom"

def pureExec (locals : List Local) (readonly : List Name) (env : Symbolic.Env) (stmt : Stmt) :=
  execControl noAtom locals readonly noLengths env stmt

theorem pure_sound (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env)
    (executed : pureExec locals readonly env code = .ok (out,flow)) :
    ∃ t, Checked p a code c flow.exit flow.values t ∧ t.frame = c.frame ∧
      LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state out ∧ ExitStack flow c t := by
  apply execControl_sound p a noAtom (fun f s t => LocalEffect f readonly s t)
    ⟨fun h => h,fun h k => h.trans k⟩ (fun _ _ => True)
    (fun _ _ => trivial) ?_ code c shape distinct agree trivial (noLengths_sound _ _) executed
  intro stmt env env' out d shape distinct agree inv lens atomic
  cases atomic

theorem control_path (live : LiveFrame fn c) (agree : Agrees c.frame c.state env)
    (todo : c.todo = .stmt code :: rest)
    (executed : pureExec fn.locals readonly env code = .ok (out,.normal)) :
    ∃ t, Path p a c t ∧ LiveFrame fn t ∧ t.frame = c.frame ∧
      LocalEffect c.frame readonly c.state t.state ∧ Agrees t.frame t.state out ∧ t.todo = rest := by
  obtain ⟨t,checked,frame,effect,after,_⟩ := pure_sound (p := p) (a := a)
    {c with todo := rest} live.shape live.distinct agree executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have finalTodo : t.todo = rest := by cases checked.segment <;> assumption
  have steps := checked.segment.path
  have safe := checked.safe
  change Steps p checked.count {c with todo := .stmt code :: rest} t at steps
  change AccessSafe p a checked.count {c with todo := .stmt code :: rest} at safe
  rw [Split.restore_todo todo] at steps safe
  exact ⟨t,⟨checked.count,steps,safe,checked.immutable,frame,callers⟩,
    live.local frame callers effect,frame,effect,after,finalTodo⟩

theorem control_pair (sync : Sync o f v current cursor)
    (protects : ∀ name ∈ Scan.scanKeep, name ∈ readonly)
    (agreeF : Agrees f.frame f.state envF) (agreeV : Agrees v.frame v.state envV)
    (todoF : f.todo = .stmt codeF :: restF) (todoV : v.todo = .stmt codeV :: restV)
    (execF : pureExec LaserFragment.fn_934.locals readonly envF codeF = .ok (outF,.normal))
    (execV : pureExec shapeScan.locals readonly envV codeV = .ok (outV,.normal)) :
    ∃ t u, PairedPath o f v t u ∧ Sync o t u current cursor ∧
      Agrees t.frame t.state outF ∧ Agrees u.frame u.state outV ∧
      t.todo = restF ∧ u.todo = restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  obtain ⟨t,pathF,_,frameF,localF,afterF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) sync.frozenLive agreeF todoF execF
  obtain ⟨u,pathV,_,frameV,localV,afterV,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) sync.variantLive agreeV todoV execV
  have params (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) :
      name ∈ readonly := protects name (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := effect_of_local sync.frozenLive frameF pathF.callers (localF.restrict params)
  have effectV := effect_of_local sync.variantLive frameV pathV.callers
    (localV.restrict (by intro name member; apply params name; rwa [ScanProgress.params_eq] at member))
  have paired := paired_read pathF pathV effectF effectV
  have inv := Scan.invariant_of_local sync.frozenInv frameF (localF.restrict protects)
  have endRead : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorRead : Inputs u [("i@1393",u64 cursor)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    rw [frameV,localV.2.2.2.2.2 "i@1393" (protects _ (by simp [Scan.scanKeep]))]
    exact sync.cursorRead ("i@1393",u64 cursor) (by simp)
  exact ⟨t,u,paired,sync_after_read sync paired effectF effectV (by simp)
    inv endRead cursorRead (by simp),afterF,afterV,todoT,todoU,
    (fun name member => by rw [frameF]; exact localF.2.2.2.2.2 name member),
    (fun name member => by rw [frameV]; exact localV.2.2.2.2.2 name member)⟩

#print axioms pure_sound
#print axioms control_pair
end S4Shape.V2.ScanJoint
