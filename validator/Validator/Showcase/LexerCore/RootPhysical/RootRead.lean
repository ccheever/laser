import Validator.Showcase.LexerCore.RootPhysical.RootControl
import Validator.Showcase.LexerCore.RootPhysical.PhysicalSearch
import Validator.Showcase.LexerCore.AtCall

/-!
[inferred] The sole comment-lookahead callback executes the already-proved at
summary at its real root call site. All other reads use initialized byte rules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual safe helper calls in the physical-line prefix.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def RootReadInv (a : EntryInput) (m : Mem) (f : Frame) (s : State) : Prop :=
  Source a (view f s) ∧ LiveFrame LaserFragment.fn_935 (view f s) ∧ s.mem = m

def atAtom (a : EntryInput) (m : Mem) (known : Env) : Stmt → EvalM (Env × Flow)
  | .call ["$callResult106"] "at" [.buffer "b",.value (.local "$callArgument105")] _ => do
    match ← Symbolic.read known "$callArgument105" with
    | .bits .w64 i => pure (("$callResult106",u8 (if i.toNat < a.n+64 then byteAt a m i.toNat else 0))::known,.normal)
    | _ => throw "lookahead argument is not a size"
  | _ => throw "not the physical-line lookahead call"

def rootAtom (a : EntryInput) (m : Mem) (names : List Name) (known : Env) (stmt : Stmt) : EvalM (Env × Flow) :=
  match stmt with
  | .load _ _ _ _ _ => controlReadAtom LaserFragment.fn_935.locals names (Scan.sourceLengths a)
      (byteFetch "b" a.source (a.n+64) m) known stmt
  | _ => atAtom a m known stmt

theorem root_read_preserve (effect : AllocRead names f s t) (inv : RootReadInv a m f s) :
    RootReadInv a m f t := by
  rcases inv with ⟨src,live,mem⟩
  exact ⟨source_of_same_bytes src rfl effect.memory effect.initialized,
    alloc_live live rfl rfl effect,effect.memory.trans mem⟩

private theorem call_sound (a : EntryInput) (helpers : HelperSummaries a) (m : Mem)
    (names : List Name) (known : Env) (c : Config) (site : Site) (i : BitVec 64)
    (agree : Agrees c.frame c.state known) (inv : RootReadInv a m c.frame c.state)
    (scope : c.callers = []) (writable : "$callResult106" ∉ names)
    (ri : Symbolic.read known "$callArgument105" = .ok (.bits .w64 i)) :
    ∃ t, Checked lexerS3 a
      (.call ["$callResult106"] "at" [.buffer "b",.value (.local "$callArgument105")] site) c .normal [] t ∧
      t.frame = c.frame ∧ AllocRead names c.frame c.state t.state ∧
      Agrees t.frame t.state (("$callResult106",u8 (if i.toNat < a.n+64 then byteAt a m i.toNat else 0))::known) ∧
      ExitStack .normal c t := by
  have live : LiveFrame LaserFragment.fn_935 c := by
    have h := Split.live_todo inv.2.1 c.todo
    have same : {view c.frame c.state with todo := c.todo} = c := by
      cases c; simp_all [view]
    simpa only [same] using h
  obtain ⟨target,binding,decl⟩ := binding_of_decl live.shape decl64
  have type : target.decl.ty = .int .w8 .unsigned .machine := by rw [decl]
  have bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell := fun b hb => (live.bounds b hb).1
  have arg := agree _ _ ri
  obtain ⟨t,checked,frame,callers,value,mem,init,grows,fresh,cells,delta,trace,reads⟩ :=
    at_call_checked a helpers.at c "$callResult106" "$callArgument105" site i binding type
      (bounds _ (binding_member binding)) arg inv.1 live.fresh
      (by rw [live.function]; decide) (by simp [scope])
  have effect : AllocRead names c.frame c.state t.state := by
    refine ⟨by omega,mem,init,?_,?_,fun _ _ => fresh,delta,trace,?_⟩
    · intro cell old outside
      exact cells cell old (fun eq => outside target (binding_member binding) eq.symm)
    · intro n member
      have other : n ≠ "$callResult106" := by intro eq; subst n; exact writable member
      have h := read_preserved_except live.distinct bounds binding frame cells other
      simpa only [frame] using h
    · intro e he hw
      by_cases zero : e.bytes = 0
      · exact zero
      · have positive : 0 < e.bytes := by omega
        exact False.elim (reads e he hw 0 positive)
  have resultRead : t.frame.read t.state "$callResult106" =
      .ok (u8 (if i.toNat < a.n+64 then byteAt a m i.toNat else 0)) := by
    simpa only [inv.2.2] using value
  refine ⟨t,checked,frame,effect,?_,trivial⟩
  intro n v hv
  rw [Symbolic.read_cons] at hv
  by_cases same : "$callResult106" = n
  · subst n
    simp only [↓reduceIte,Except.ok.injEq] at hv
    cases hv
    exact resultRead
  · have old : Symbolic.read known n = .ok v := by simpa only [same,↓reduceIte] using hv
    rw [read_preserved_except live.distinct bounds binding frame cells (Ne.symm same)]
    exact agree _ _ old

private theorem atom_sound (a : EntryInput) (helpers : HelperSummaries a) (m : Mem)
    (names : List Name) (writable : "$callResult106" ∉ names)
    (stmt : Stmt) (known after : Env) (out : Flow) (c : Config)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_935.locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state known)
    (inv : RootReadInv a m c.frame c.state) (scope : c.callers = [])
    (lens : ∀ n, Sound (Scan.sourceLengths a n) (FragmentV1.eval c.frame c.state (.len n)))
    (run : rootAtom a m names known stmt = .ok (after,out)) :
    ∃ t, Checked lexerS3 a stmt c out.exit out.values t ∧ t.frame = c.frame ∧
      AllocRead names c.frame c.state t.state ∧ Agrees t.frame t.state after ∧ ExitStack out c t := by
  cases stmt with
  | load dst buf idx field check =>
    have readRun : execControl (controlReadAtom LaserFragment.fn_935.locals names (Scan.sourceLengths a)
        (byteFetch "b" a.source (a.n+64) c.state.mem)) LaserFragment.fn_935.locals names (Scan.sourceLengths a)
        known (.load dst buf idx field check) = .ok (after,out) := by
      simpa only [execControl,rootAtom,inv.2.2] using run
    obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a _ c shape distinct agree
      lens (Scan.source_fetch inv.1) readRun
    exact ⟨t,checked,frame,alloc_of_read effect,agree,stack⟩
  | call dst callee args site =>
    simp only [rootAtom,atAtom] at run
    split at run
    next =>
      rename_i matched matchedSite shapeEq
      cases shapeEq
      obtain ⟨v,hv,run⟩ := bind_ok.mp run
      cases v with
      | bits width bits =>
        cases width <;> simp only at run
        all_goals try contradiction
        case w64 =>
          simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
          rcases run with ⟨rfl,rfl⟩
          exact call_sound a helpers m names known c site bits agree inv scope writable hv
      | _ => contradiction
    next => contradiction
  | _ => simp [rootAtom,atAtom] at run

theorem root_exec_sound (a : EntryInput) (helpers : HelperSummaries a) (m : Mem)
    (names : List Name) (writable : "$callResult106" ∉ names) (stmt : Stmt) (c : Config)
    (known after : Env) (out : Flow)
    (agree : Agrees c.frame c.state known) (inv : RootReadInv a m c.frame c.state) (scope : c.callers = [])
    (run : execControl (rootAtom a m names) LaserFragment.fn_935.locals names (Scan.sourceLengths a)
      known stmt = .ok (after,out)) :
    ∃ t, Checked lexerS3 a stmt c out.exit out.values t ∧ t.frame = c.frame ∧
      AllocRead names c.frame c.state t.state ∧ Agrees t.frame t.state after ∧ ExitStack out c t := by
  have effects : EffectSystem names (AllocRead names) :=
    ⟨fun h => alloc_of_read (ReadEffect.localUpdate h),fun h k => h.trans k⟩
  exact exec_fixed_callers lexerS3 a [] (rootAtom a m names) (AllocRead names) effects
    (RootReadInv a m) (fun h hi => root_read_preserve h hi) (atom_sound a helpers m names writable)
    stmt c inv.2.1.shape inv.2.1.distinct agree inv scope (Scan.source_lengths inv.1) run

#print axioms root_exec_sound
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
