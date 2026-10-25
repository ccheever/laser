import Validator.Showcase.LexerCore.ScanDecimal.DigitLoop
import Validator.Showcase.LexerCore.MutableEffect

/-!
[inferred] Decimal paths move the cursor without spending token credit. Local
updates retain the complete caller effect and initialized memory resources.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — cursor progress preserves scan resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c t : Config} {initial current : LexState}
  {start finish cursor next available badCol : Nat} {ro : List Name} {flow : Flow} {stmt : Stmt}

 theorem invariant_at (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame = c.frame) (mem : t.state.mem = c.state.mem)
    (init : t.state.initialized = c.state.initialized) (lower : cursor ≤ next) (upper : next ≤ finish)
    (inputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 next)]))
    (bad : Inputs t [("bad_col@1360",u32 badCol)]) (badLower : 1 ≤ badCol)
    (badUpper : badCol ≤ finish-initial.base+1) :
    ScanInvariant a t initial current start finish next available := by
  rcases inv with ⟨src,toks,pool,bounded,ordered,curBound,finishBound,nref,line,base,
    seen,depth,ntok,_,_,prefix_,credit,room,tail⟩
  refine ⟨source_of_same_bytes src frame mem init,tokens_of_same_bytes toks frame mem init,
    pool_of_same_bytes pool frame mem init,bounded,by omega,upper,finishBound,nref,line,base,
    by omega,by omega,ntok,inputs,⟨badCol,bad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes prefix_ mem init,credit,by omega,?_⟩
  rcases tail with ⟨mono,space,capacity⟩
  exact ⟨mono,by omega,capacity⟩

 theorem preserved_inputs (frame : t.frame = c.frame) (effect : ReadEffect ro c.frame c.state t.state)
    (inputs : Inputs c e) (names : ∀ nv ∈ e, nv.1 ∈ ro) : Inputs t e := by
  intro nv member
  change t.frame.read t.state nv.1 = .ok nv.2
  rw [frame]
  have read : c.frame.read t.state nv.1 = c.frame.read c.state nv.1 :=
    effect.1.2.2.2.2.2 nv.1 (names nv member)
  exact read.trans (inputs nv member)

 theorem invariant_after_read (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame = c.frame) (effect : ReadEffect ro c.frame c.state t.state)
    (names : ∀ name ∈ Scan.scanReadonly, name ∈ ro)
    (lower : cursor ≤ next) (upper : next ≤ finish)
    (read : t.frame.read t.state "i@1393" = .ok (u64 next)) :
    ScanInvariant a t initial current start finish next available := by
  rcases inv with ⟨src,toks,pool,bounded,ordered,curBound,finishBound,nref,line,base,
    seen,depth,ntok,inputs,⟨col,bad,badLower,badUpper⟩,prefix_,credit,room,tail⟩
  have stateInputs : Inputs c (current.values "s@1319") := fun nv member =>
    inputs nv (List.mem_append_left _ member)
  have stateNames : ∀ nv ∈ current.values "s@1319", nv.1 ∈ ro := by
    intro nv member
    apply names
    simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [Scan.scanReadonly]
  have newState := preserved_inputs frame effect stateInputs stateNames
  have newBad := preserved_inputs frame effect bad (by
    intro nv member; simp only [List.mem_singleton] at member; subst nv
    exact names _ (by simp [Scan.scanReadonly]))
  apply invariant_at (badCol := col)
    ⟨src,toks,pool,bounded,ordered,curBound,finishBound,nref,line,base,seen,depth,ntok,
      inputs,⟨col,bad,badLower,badUpper⟩,prefix_,credit,room,tail⟩ frame effect.1.2.1 effect.1.2.2.1 lower upper
  · intro nv member
    rcases List.mem_append.mp member with member | member
    · exact newState nv member
    · have eq : nv = ("i@1393",u64 next) := List.mem_singleton.mp member
      subst nv; exact read
  · exact newBad
  · exact badLower
  · exact badUpper

 theorem read_effect (live : LiveFrame LaserFragment.fn_934 c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : ReadEffect ro c.frame c.state t.state)
    (names : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ ro) :
    Effect LaserFragment.fn_934 c t (fun _ => False) scanMutable := by
  have base := effect_of_local_except
    (after := {t with state := {t.state with accesses := c.state.accesses}})
    live frame callers effect.1 names
  rcases base with ⟨frame,callers,next,fresh,bytes,init,cells,params,_⟩
  obtain ⟨delta,trace,reads⟩ := effect.2
  refine ⟨frame,callers,next,fresh,bytes,init,cells,params,delta,trace,?_⟩
  intro e member wrote j bound
  have noWrite := reads e member
  rw [wrote] at noWrite
  contradiction

 theorem checked_path (live : LiveFrame LaserFragment.fn_934 c)
    (checked : Checked lexerS3 a stmt c flow.exit flow.values t)
    (frame : t.frame = c.frame) (effect : ReadEffect ro c.frame c.state t.state)
    (names : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ ro) :
    ScanSplit.Path a initial start finish {c with todo := .stmt stmt :: c.todo} t := by
  have callers : t.callers = c.callers := by cases flow <;> cases checked.segment <;> assumption
  exact ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,
    (read_effect live frame callers effect names).weaken (fun _ impossible => False.elim impossible)⟩

 theorem readonly_names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
    (_mutable : name ∉ scanMutable) : name ∈ Scan.scanReadonly := by
  rwa [Scan.scan_readonly] at member

 theorem finite_checked (a : EntryInput) (c : Config) (stmt : Stmt) (e e' : Env) (ro : List Name)
    (live : LiveFrame LaserFragment.fn_934 c) (source : Source a c) (inputs : Inputs c e)
    (run : execControl (controlReadAtom LaserFragment.fn_934.locals ro (Scan.sourceLengths a)
        (byteFetch "b" a.source (a.n+64) c.state.mem)) LaserFragment.fn_934.locals ro
        (Scan.sourceLengths a) e stmt = .ok (e',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect ro c.frame c.state t.state ∧ Agrees t.frame t.state e' := by
  obtain ⟨t,hc,hf,he,ha,_⟩ := execControlRead_sound lexerS3 a stmt c live.shape live.distinct
    (agrees_of_inputs inputs) (Scan.source_lengths source) (Scan.source_fetch source) run
  exact ⟨t,hc,hf,he,ha⟩

end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
