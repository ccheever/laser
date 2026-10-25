import Validator.Showcase.LexerCore.ScanDecimal.LoopAtom

/-!
[inferred] Structured execution combines the existing byte-load rules with the
proved loop callback. The frame and source snapshot are explicit invariants.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose finite decimal routing paths.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def numberKeep : List Name := Scan.scanReadonly ++ ["begin@1610"]

noncomputable def numberAtom (a : EntryInput) (m : Mem) (e : Env) (s : Stmt) : EvalM (Env × Flow) :=
  match s with
  | .load _ _ _ _ _ => controlReadAtom LaserFragment.fn_934.locals numberKeep (Scan.sourceLengths a)
      (byteFetch "b" a.source (a.n+64) m) e s
  | .while _ _ _ _ => loopAtom a m e s
  | _ => .error "not a decimal memory or loop atom"

noncomputable def numberExec (a : EntryInput) (m : Mem) (e : Env) (s : Stmt) : EvalM (Env × Flow) :=
  execControl (numberAtom a m) LaserFragment.fn_934.locals numberKeep (Scan.sourceLengths a) e s

 theorem number_loop (k : Loop) : numberExec a m e (loopCode k) = loopAtom a m e (loopCode k) := by
  cases k <;> rfl

 theorem number_loop_certificate (k : Loop) (a : EntryInput) (m : Mem) (e : Env) (cursor finish : Nat)
    (cur : sizeRead e "i@1393" = .ok cursor) (last : sizeRead e "end@1289" = .ok finish)
    (bounds : cursor ≤ finish ∧ finish ≤ a.n) :
    numberExec a m e (loopCode k) = .ok (loopOutput e (endpoint a m cursor finish),.normal) := by
  rw [number_loop,loopAtom_code]
  simp [cur,last,Bind.bind,Except.bind,bounds,Pure.pure,Except.pure]

 theorem restrict_read (h : ReadEffect large f s t) (subset : ∀ n ∈ small, n ∈ large) :
    ReadEffect small f s t :=
  ⟨⟨h.1.1,h.1.2.1,h.1.2.2.1,rfl,h.1.2.2.2.2.1,
    fun n member => h.1.2.2.2.2.2 n (subset n member)⟩,h.2⟩

 theorem number_exec_sound (a : EntryInput) (c : Config) (s : Stmt) (e e' : Env)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals)
    (distinct : CellDistinct c.frame) (src : Source a c) (agree : Agrees c.frame c.state e)
    (run : numberExec a c.state.mem e s = .ok (e',flow)) :
    ∃ t, Checked lexerS3 a s c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect numberKeep c.frame c.state t.state ∧ Agrees t.frame t.state e' ∧ ExitStack flow c t := by
  apply execControl_sound lexerS3 a (numberAtom a c.state.mem) (ReadEffect numberKeep)
    (readEffectSystem numberKeep)
    (fun f state => f = c.frame ∧ state.mem = c.state.mem ∧ state.initialized = c.state.initialized)
    (fun he hi => ⟨hi.1,he.1.2.1.trans hi.2.1,he.1.2.2.1.trans hi.2.2⟩)
    ?_ s c shape distinct agree ⟨rfl,rfl,rfl⟩ (Scan.source_lengths src) run
  intro stmt env env' out d dShape dDistinct dAgree inv lens atomic
  have dSource : Source a d := source_of_same_bytes src inv.1 inv.2.1 inv.2.2
  cases stmt with
  | load dst buf idx field check =>
    have reads : FetchSound lexerS3 a d.frame d.state.mem d.state.initialized
        (byteFetch "b" a.source (a.n+64) d.state.mem) := Scan.source_fetch dSource
    have executed : execControl (controlReadAtom LaserFragment.fn_934.locals numberKeep
        (Scan.sourceLengths a) (byteFetch "b" a.source (a.n+64) d.state.mem))
        LaserFragment.fn_934.locals numberKeep (Scan.sourceLengths a) env
        (.load dst buf idx field check) = .ok (env',out) := by
      simpa only [numberAtom,execControl,←inv.2.1] using atomic
    obtain ⟨t,path,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a
      (.load dst buf idx field check) d dShape dDistinct dAgree lens reads executed
    exact ⟨t,path,frame,effect,agree,stack⟩
  | «while» prep cond ann body =>
    obtain ⟨t,path,frame,effect,agree,stack⟩ := loopAtom_sound a d env env'
      (.while prep cond ann body) dShape dDistinct dSource dAgree
      (by simpa only [numberAtom,execControl,byteFetch,Hoare.CoreRules.Symbolic.byteFetch,←inv.2.1] using atomic)
    exact ⟨t,path,frame,restrict_read effect (by
      intro name member
      simp only [numberKeep,List.mem_append,List.mem_singleton] at member
      rcases member with member | rfl
      · exact List.mem_append_left _ member
      · simp [keep]),agree,stack⟩
  | _ => contradiction

#print axioms number_exec_sound
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
