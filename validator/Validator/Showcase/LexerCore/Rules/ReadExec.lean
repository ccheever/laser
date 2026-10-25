import Validator.Showcase.LexerCore.Rules.ReadOnly

/-!
[inferred] Adapted from C1's in-progress rules (read 2026-10-25), for later deduplication.
[inferred] Finite symbolic execution with read-only memory. The fetch oracle
does not certify itself: every successful fetch needs its real address check,
loaded value, initialized bytes, and region permission. Its fixed byte snapshot
is preserved throughout execution by `ReadEffect`.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked memory and explicit locals.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic

abbrev Fetch := Name → Nat → Name → EvalM Value

def readAtom (locals : List Local) (readonly : List Name) (lengths : Name → EvalM Value)
    (fetch : Fetch) (env : Env) : Stmt → EvalM (Env × Option (List Value))
  | .load dst buf idx field _ => do
    let i ← (← eval env lengths idx).asNat
    let v ← fetch buf i field
    let decl ← (locals.find? (·.name == dst)).toExcept "symbolic undeclared load destination"
    if dst ∈ readonly then throw "symbolic load into protected parameter"
    else if decl.ty.accepts v then pure ((dst,v)::env, none)
    else throw "symbolic load type mismatch"
  | _ => throw "symbolic read-only statement not supported"

def FetchSound (p : Program) (a : EntryInput) (f : Frame) (mem : Mem)
    (initialized : Addr → Bool) (fetch : Fetch) : Prop :=
  ∀ (s : State) buf idx field i v (check : Check),
    s.mem = mem → s.initialized = initialized →
    (FragmentV1.eval f s idx >>= Value.asNat) = .ok i → fetch buf i field = .ok v →
    ∃ b fld addr, accessAddress p f s buf idx field false = .ok (b,fld,addr,true) ∧
      fld.ty.read s.mem addr = v ∧
      AccessAllowed p a s ⟨b.region,b.role,false,addr,fld.ty.bytes,check.site⟩

theorem execRead_sound (p : Program) (a : EntryInput) (stmt : Stmt) (c : Config)
    (shape : c.frame.bindings.map (·.decl) = locals) (distinct : CellDistinct c.frame)
    (agree : Agrees c.frame c.state env)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n)))
    (reads : FetchSound p a c.frame c.state.mem c.state.initialized fetch)
    (run : execWith (readAtom locals readonly lengths fetch) locals readonly lengths env stmt =
      .ok (env',out)) :
    ∃ t, Checked p a stmt c (exitOf out) (valuesOf out) t ∧ t.frame = c.frame ∧
      ReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' := by
  apply execWith_sound p a _ (ReadEffect readonly) (readEffectSystem readonly)
    (fun f s => f = c.frame ∧ s.mem = c.state.mem ∧ s.initialized = c.state.initialized)
    (fun he hi => ⟨hi.1, he.1.2.1.trans hi.2.1, he.1.2.2.1.trans hi.2.2⟩)
    ?_ stmt c shape distinct agree ⟨rfl,rfl,rfl⟩ lens run
  intro stmt env env' out d shape distinct agree inv lens run
  cases stmt with
  | load dst buf idx field check =>
    rcases bind_ok.mp run with ⟨vIdx,hidx,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    rcases bind_ok.mp run with ⟨v,hv,run⟩
    rcases bind_ok.mp run with ⟨decl,hd,run⟩
    have hdecl : locals.find? (·.name == dst) = some decl := by
      cases he : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
    by_cases hro : dst ∈ readonly
    · simp [hro] at run
    · by_cases ht : decl.ty.accepts v = true
      · simp only [hro, ↓reduceIte, ht, Pure.pure, Except.pure, Except.ok.injEq,
          Prod.mk.injEq] at run
        rcases run with ⟨rfl,rfl⟩
        have heval : (FragmentV1.eval c.frame d.state idx >>= Value.asNat) = .ok i := by
          rw [← inv.1, eval_sound agree lens idx vIdx hidx]
          simpa only [Bind.bind, Except.bind] using hi
        obtain ⟨b,fld,addr,ha,hvalue,hallowed⟩ :=
          reads d.state buf idx field i v check inv.2.1 inv.2.2 heval hv
        rw [← inv.1] at ha
        exact symbolic_load p a d shape distinct agree hdecl ht hro ha hvalue hallowed
      · simp [hro,ht] at run
  | _ => contradiction

#print axioms execRead_sound
end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
