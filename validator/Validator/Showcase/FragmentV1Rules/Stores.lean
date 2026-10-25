import Validator.Showcase.FragmentV1Rules.Tracked

/-!
[inferred] Finite write-only programs can track a byte-state model separately
from symbolic locals. Lookup certificates prove actual addresses, permissions,
and immutable-region preservation for every accepted store.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked writes with explicit effects.
-/
namespace Validator.Showcase.FragmentV1.Hoare
open Symbolic
variable {f : Frame} {s t model : State} {readonly : List Name}

/-- The tracked model owns byte state and the log. Actual local cells retain
the ordinary frame footprint, independently of the model's unused cells. -/
def StoreRelation (before : Config) (readonly : List Name) (f : Frame) (s model : State) : Prop :=
  f = before.frame ∧
  LocalEffect f readonly before.state
    {s with mem := before.state.mem,initialized := before.state.initialized,accesses := before.state.accesses} ∧
  s.mem = model.mem ∧ s.initialized = model.initialized ∧ s.accesses = model.accesses

theorem storeRelation_refl (before : Config) (readonly : List Name) :
    StoreRelation before readonly before.frame before.state before.state :=
  ⟨rfl,LocalEffect.refl _ _ _,rfl,rfl,rfl⟩

theorem storeRelation_local (h : LocalEffect f readonly s t)
    (rel : StoreRelation before readonly f s model) : StoreRelation before readonly f t model := by
  refine ⟨rel.1,?_,h.2.1.trans rel.2.2.1,h.2.2.1.trans rel.2.2.2.1,h.2.2.2.1.trans rel.2.2.2.2⟩
  have hp := rel.2.1
  exact ⟨h.1.trans hp.1,rfl,rfl,rfl,
    fun cell hc => (h.2.2.2.2.1 cell hc).trans (hp.2.2.2.2.1 cell hc),
    fun n hn => (h.2.2.2.2.2 n hn).trans (hp.2.2.2.2.2 n hn)⟩

def storedState (s : State) (b : Buffer) (fld : Field) (addr : Addr) (v : Value) (site : Site) : State :=
  recordAccess (({s with mem := v.write s.mem addr}).markInitialized addr fld.ty.bytes) b fld addr true site

theorem storeRelation_store (rel : StoreRelation before readonly f s model) :
    StoreRelation before readonly f (storedState s b fld addr v site) (storedState model b fld addr v site) := by
  refine ⟨rel.1,rel.2.1,?_,?_,?_⟩
  · simp only [storedState,recordAccess,State.markInitialized,rel.2.2.1]
  · simp only [storedState,recordAccess,State.markInitialized,rel.2.2.2.1]
  · simp only [storedState,recordAccess,State.markInitialized,rel.2.2.2.2]

abbrev StoreLookup := Name → Nat → Name → EvalM (Buffer × Field × Addr)

def storeAtom (lookup : StoreLookup) (lengths : Name → EvalM Value)
    (env : Env × State) : Stmt → EvalM ((Env × State) × Option (List Value))
  | .store buf idx field expr check => do
    let i ← (← Symbolic.eval env.1 lengths idx).asNat
    let (b,fld,addr) ← lookup buf i field
    let v ← Symbolic.eval env.1 lengths expr
    if fld.ty.accepts v then
      pure ((env.1,storedState env.2 b fld addr v check.site),none)
    else throw "symbolic store type mismatch"
  | .checkAccess buf idx [field] true _ => do
    let i ← (← Symbolic.eval env.1 lengths idx).asNat
    let _ ← lookup buf i field
    pure (env,none)
  | _ => throw "symbolic store statement unsupported"

theorem checked_checkAccess_one (p : Program) (a : EntryInput) (c : Config)
    (address : accessAddress p c.frame c.state buf idx field write = .ok (b,fld,addr,true)) :
    Checked p a (.checkAccess buf idx [field] write check) c .normal [] c := by
  apply checked_step p a c c
  · simp only [step,perform,performStmt,List.isEmpty_cons,List.mapM_cons,List.mapM_nil,
      address,Bind.bind,Except.bind,Pure.pure,Except.pure,List.all_cons,List.all_nil]
    rfl
  · rfl
  · rfl
  · exact Or.inl rfl
  · exact immutable_refl p a _

/-- These premises may be proved from an allocation context once, and then
reused at every local state reached by a write-only helper. -/
structure StoreLookupSound (p : Program) (a : EntryInput) (f : Frame) (lookup : StoreLookup) : Prop where
  address : ∀ s buf idx field i b fld addr,
    (FragmentV1.eval f s idx >>= Value.asNat) = .ok i →
    lookup buf i field = .ok (b,fld,addr) →
    accessAddress p f s buf idx field true = .ok (b,fld,addr,true)
  allowed : ∀ s buf i field b fld addr site,
    lookup buf i field = .ok (b,fld,addr) →
    AccessAllowed p a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩
  immutable : ∀ (s : State) buf i field b fld addr (v : Value),
    lookup buf i field = .ok (b,fld,addr) → fld.ty.accepts v = true →
    ImmutablePreserved p a s.mem (v.write s.mem addr)

variable {env env' : Env × State}

theorem execStores_sound (p : Program) (a : EntryInput) (before : Config)
    (lookup : StoreLookup) (sound : StoreLookupSound p a before.frame lookup)
    (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env.1)
    (rel : StoreRelation before readonly c.frame c.state env.2)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n)))
    (run : execTracked (storeAtom lookup lengths) locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Checked p a stmt c (exitOf out) (valuesOf out) t ∧ t.frame = c.frame ∧
      StoreRelation before readonly t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
  apply execTracked_sound p a _ (StoreRelation before readonly) storeRelation_local ?_
    stmt c shape distinct agree rel lens run
  intro stmt env env' out c shape distinct agree rel lens run
  have hf : c.frame = before.frame := rel.1
  cases stmt with
  | store buf idx field expr check =>
    rcases bind_ok.mp run with ⟨vindex,hindex,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    rcases bind_ok.mp run with ⟨⟨b,fld,addr⟩,hl,run⟩
    rcases bind_ok.mp run with ⟨v,hv,run⟩
    by_cases ht : fld.ty.accepts v = true
    · simp only [ht,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      have heval : (FragmentV1.eval c.frame c.state idx >>= Value.asNat) = .ok i := by
        rw [eval_sound agree lens idx vindex hindex]
        simpa only [Bind.bind,Except.bind] using hi
      have address := sound.address c.state buf idx field i b fld addr (by simpa only [hf] using heval) hl
      rw [← hf] at address
      exact ⟨_,checked_store p a c address (eval_sound agree lens expr v hv) ht
        (sound.allowed _ _ _ _ _ _ _ _ hl) (sound.immutable _ _ _ _ _ _ _ _ hl ht),rfl,
        storeRelation_store rel,agree⟩
    · simp [ht] at run
  | checkAccess buf idx fields write check =>
    cases fields with
    | nil => contradiction
    | cons field rest =>
      cases rest with
      | cons => contradiction
      | nil =>
        cases write with
        | false => contradiction
        | true =>
          rcases bind_ok.mp run with ⟨vindex,hindex,run⟩
          rcases bind_ok.mp run with ⟨i,hi,run⟩
          rcases bind_ok.mp run with ⟨⟨b,fld,addr⟩,hl,run⟩
          simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
          rcases run with ⟨rfl,rfl⟩
          have heval : (FragmentV1.eval c.frame c.state idx >>= Value.asNat) = .ok i := by
            rw [eval_sound agree lens idx vindex hindex]
            simpa only [Bind.bind,Except.bind] using hi
          have address := sound.address c.state buf idx field i b fld addr (by simpa only [hf] using heval) hl
          rw [← hf] at address
          exact ⟨c,checked_checkAccess_one p a c address,rfl,rel,agree⟩
  | _ => contradiction

#print axioms execStores_sound
end Validator.Showcase.FragmentV1.Hoare
