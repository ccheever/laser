import Validator.Showcase.FragmentV1Rules.Stores
import Validator.Showcase.FragmentV1Rules.StoreMemory
import Validator.Showcase.LexerCore.RootStructural.StoreEffects

/-! [inferred] C1's tracked store evaluator extended by checked reads of the same byte model.
The model never supplies a successful access: lookup soundness, initialization,
and every actual load/store transition remain explicit proof obligations.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized copies and token read-modify-write paths.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

variable {f : Frame} {s model : State} {b : Buffer} {fld : Field} {addr : Addr} {site : Site}

def readStoreAtom (lookup : StoreLookup) (locals : List Local) (readonly : List Name)
    (lengths : Name → EvalM Value) (env : Env × State) : Stmt → EvalM ((Env × State) × Option (List Value))
  | .load dst buf idx field check => do
    let i ← (← Symbolic.eval env.1 lengths idx).asNat
    let (b,fld,addr) ← lookup buf i field
    if !initializedRange env.2 addr fld.ty.bytes then throw "symbolic uninitialized record read"
    let v := fld.ty.read env.2.mem addr
    let decl ← (locals.find? (·.name == dst)).toExcept "symbolic undeclared load destination"
    if dst ∈ readonly then throw "symbolic load into hro parameter"
    else if decl.ty.accepts v then
      pure (((dst,v)::env.1,recordAccess env.2 b fld addr false check.site),none)
    else throw "symbolic load type mismatch"
  | stmt => storeAtom lookup lengths env stmt

theorem storeRelation_record (rel : StoreRelation before readonly f s model) :
    StoreRelation before readonly f (recordAccess s b fld addr write site)
      (recordAccess model b fld addr write site) := by
  exact ⟨rel.1,rel.2.1,rel.2.2.1,rel.2.2.2.1,by simp only [recordAccess,rel.2.2.2.2]⟩

theorem read_address_of_write
    (address : accessAddress p f s buf idx field true = .ok (b,fld,addr,true))
    (initialized : initializedRange s addr fld.ty.bytes = true) :
    accessAddress p f s buf idx field false = .ok (b,fld,addr,true) := by
  unfold accessAddress at address ⊢
  rcases bind_ok.mp address with ⟨b',hb,address⟩
  rcases bind_ok.mp address with ⟨layout,hl,address⟩
  simp only [hb,hl,Bind.bind,Except.bind] at address ⊢
  split at address
  next bad => contradiction
  next valid =>
    simp only [valid,↓reduceIte]
    rcases bind_ok.mp address with ⟨fld',hf,address⟩
    rcases bind_ok.mp address with ⟨value,hv,address⟩
    rcases bind_ok.mp address with ⟨i,hi,address⟩
    simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at address
    rcases address with ⟨rfl,rfl,rfl,ok⟩
    simp only [hf,hv,hi,Bind.bind,Except.bind,Pure.pure,Except.pure,initialized]
    have bounds : (decide (i < b'.length) && decide (b'.base.toNat+b'.length*layout.stride ≤ 2^64) &&
      (b'.base.toNat % layout.alignment == 0) &&
      decide (b'.base.toNat+i*layout.stride+fld'.offset+fld'.ty.bytes ≤ 2^64)) = true := by
      exact (Bool.and_eq_true_iff.mp ok).1
    simp only [bounds,Bool.true_and,Bool.false_eq_true,↓reduceIte]

theorem allowed_read_of_write
    (allowed : AccessAllowed p a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩)
    (initialized : initializedRange s addr fld.ty.bytes = true) :
    AccessAllowed p a s ⟨b.region,b.role,false,addr,fld.ty.bytes,site⟩ := by
  rcases allowed with ⟨r,hr,name,role,nowrap,lower,upper,_⟩
  refine ⟨r,hr,name,role,nowrap,lower,upper,?_⟩
  intro i hi
  exact List.all_eq_true.mp initialized i (List.mem_range.mpr hi)

theorem execReadStores_sound (p : Program) (a : EntryInput) (before : Config)
    (lookup : StoreLookup) (sound : StoreLookupSound p a before.frame lookup)
    (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env.1)
    (rel : StoreRelation before readonly c.frame c.state env.2)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n)))
    (run : execTracked (readStoreAtom lookup locals readonly lengths) locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Checked p a stmt c (exitOf out) (valuesOf out) t ∧ t.frame = c.frame ∧
      StoreRelation before readonly t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
  apply execTracked_sound p a _ (StoreRelation before readonly) storeRelation_local ?_
    stmt c shape distinct agree rel lens run
  intro stmt env env' out d shape distinct agree rel lens run
  have frame : d.frame = before.frame := rel.1
  cases stmt with
  | load dst buf idx field check =>
    rcases bind_ok.mp run with ⟨vIdx,hidx,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    rcases bind_ok.mp run with ⟨⟨b,fld,addr⟩,lookupEq,run⟩
    have initialized : initializedRange env.2 addr fld.ty.bytes = true := by
      by_cases h : initializedRange env.2 addr fld.ty.bytes = true
      · exact h
      · simp [h] at run
        contradiction
    simp only [initialized,Bool.not_true,Bool.false_eq_true,↓reduceIte] at run
    rcases bind_ok.mp run with ⟨decl,declared,run⟩
    have hdecl : locals.find? (·.name == dst) = some decl := by
      cases he : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
    by_cases hro : dst ∈ readonly
    · simp [hro] at run
    · by_cases typed : decl.ty.accepts (fld.ty.read env.2.mem addr) = true
      · simp only [hro,↓reduceIte,typed,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
        rcases run with ⟨rfl,rfl⟩
        have evalIndex : (FragmentV1.eval d.frame d.state idx >>= Value.asNat) = .ok i := by
          rw [eval_sound agree lens idx vIdx hidx]
          simpa only [Bind.bind,Except.bind] using hi
        have address := sound.address d.state buf idx field i b fld addr (by simpa only [frame] using evalIndex) lookupEq
        rw [←frame] at address
        have initActual : initializedRange d.state addr fld.ty.bytes = true := by
          simpa only [initializedRange,rel.2.2.2.1] using initialized
        have valueEq : fld.ty.read d.state.mem addr = fld.ty.read env.2.mem addr := by rw [rel.2.2.1]
        obtain ⟨binding,bound,bdecl⟩ := binding_of_decl shape hdecl
        have write : d.frame.write d.state dst (fld.ty.read d.state.mem addr) =
            .ok (d.state.setCell binding.cell (fld.ty.read env.2.mem addr)) := by
          simp only [Frame.write,bound,bdecl,valueEq,typed,Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]
        let t := {d with state := recordAccess (d.state.setCell binding.cell (fld.ty.read env.2.mem addr)) b fld addr false check.site}
        refine ⟨t,checked_load p a d (read_address_of_write address initActual) write
          (allowed_read_of_write (sound.allowed _ _ _ _ _ _ _ _ lookupEq) initActual) ⟨rfl,rfl⟩,rfl,?_,?_⟩
        · exact storeRelation_record (storeRelation_local (localEffect_setCell distinct bound hro) rel)
        · exact agrees_record (agrees_cons agree distinct bound)
      · simp [hro,typed] at run
  | store buf idx field expr check =>
    have run' : execTracked (storeAtom lookup lengths) locals readonly lengths env (.store buf idx field expr check) =
        .ok (env',out) := run
    exact execStores_sound p a before lookup sound d shape distinct agree rel lens run'
  | checkAccess buf idx fields write check =>
    have run' : execTracked (storeAtom lookup lengths) locals readonly lengths env (.checkAccess buf idx fields write check) =
        .ok (env',out) := run
    exact execStores_sound p a before lookup sound d shape distinct agree rel lens run'
  | _ => contradiction

#print axioms execReadStores_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
