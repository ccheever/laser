import Validator.Showcase.LexerCore.RootSplit.Contracts
import Validator.Showcase.FragmentV1Rules.StoreMemory
import Validator.Showcase.FragmentV1Rules.ReadOnly

/-!
[inferred] Recovery uses the generic tracked executor with a checked load/store
extension. The byte model never supplies an unchecked access or initialization.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — snapshot restoration and refusal writes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

structure LookupSound (p : Program) (a : EntryInput) (f : Frame) (lookup : StoreLookup) : Prop where
  stores : StoreLookupSound p a f lookup
  readAddress : ∀ s buf idx field i b fld addr,
    (FragmentV1.eval f s idx >>= Value.asNat) = .ok i →
    lookup buf i field = .ok (b,fld,addr) → initializedRange s addr fld.ty.bytes = true →
    accessAddress p f s buf idx field false = .ok (b,fld,addr,true)
  readAllowed : ∀ s buf i field b fld addr site,
    lookup buf i field = .ok (b,fld,addr) → initializedRange s addr fld.ty.bytes = true →
    AccessAllowed p a s ⟨b.region,b.role,false,addr,fld.ty.bytes,site⟩

def memoryAtom (lookup : StoreLookup) (locals : List Local) (readonly : List Name)
    (lengths : Name → EvalM Value) (env : Env × State) :
    Stmt → EvalM ((Env × State) × Option (List Value))
  | .load dst buf idx field check => do
    let i ← (← Hoare.Symbolic.eval env.1 lengths idx).asNat
    let (b,fld,addr) ← lookup buf i field
    if initializedRange env.2 addr fld.ty.bytes then
      let v := fld.ty.read env.2.mem addr
      let decl ← (locals.find? (·.name == dst)).toExcept "undeclared load destination"
      if dst ∈ readonly then throw "load into protected parameter"
      else if decl.ty.accepts v then
        pure (((dst,v)::env.1,recordAccess env.2 b fld addr false check.site),none)
      else throw "load type mismatch"
    else throw "uninitialized snapshot read"
  | stmt => storeAtom lookup lengths env stmt

theorem relation_record (rel : StoreRelation before readonly f s model) :
    StoreRelation before readonly f (recordAccess s b fld addr write site)
      (recordAccess model b fld addr write site) := by
  exact ⟨rel.1,rel.2.1,rel.2.2.1,rel.2.2.2.1,by
    simp only [recordAccess,rel.2.2.2.2]⟩

theorem execMemory_sound (p : Program) (a : EntryInput) (before : Config)
    (lookup : StoreLookup) (sound : LookupSound p a before.frame lookup)
    (c : Config) (shape : c.frame.bindings.map (·.decl) = locals)
    (distinct : CellDistinct c.frame) (agree : Agrees c.frame c.state env.1)
    (rel : StoreRelation before readonly c.frame c.state env.2)
    (lens : ∀ n, Sound (lengths n) (FragmentV1.eval c.frame c.state (.len n)))
    (run : execTracked (memoryAtom lookup locals readonly lengths) locals readonly lengths env stmt = .ok (env',out)) :
    ∃ t, Hoare.Checked p a stmt c (exitOf out) (valuesOf out) t ∧ t.frame = c.frame ∧
      StoreRelation before readonly t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
  apply execTracked_sound p a _ (StoreRelation before readonly) storeRelation_local ?_
    stmt c shape distinct agree rel lens run
  intro stmt env env' out c shape distinct agree rel lens run
  have hf : c.frame = before.frame := rel.1
  cases stmt with
  | load dst buf idx field check =>
    rcases bind_ok.mp run with ⟨vIdx,hidx,run⟩
    rcases bind_ok.mp run with ⟨i,hi,run⟩
    rcases bind_ok.mp run with ⟨⟨b,fld,addr⟩,hl,run⟩
    change (if initializedRange env.2 addr fld.ty.bytes then _ else _) = _ at run
    by_cases initialized : initializedRange env.2 addr fld.ty.bytes = true
    · simp only [initialized,↓reduceIte] at run
      rcases bind_ok.mp run with ⟨decl,hd,run⟩
      have declared : locals.find? (·.name == dst) = some decl := by
        cases he : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
      by_cases hro : dst ∈ readonly
      · simp [hro] at run
      · by_cases typed : decl.ty.accepts (fld.ty.read env.2.mem addr) = true
        · simp only [hro,↓reduceIte,typed,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
          rcases run with ⟨rfl,rfl⟩
          have actualInit : initializedRange c.state addr fld.ty.bytes = true := by
            simpa only [initializedRange,rel.2.2.2.1] using initialized
          have heval : (FragmentV1.eval c.frame c.state idx >>= Value.asNat) = .ok i := by
            rw [eval_sound agree lens idx vIdx hidx]
            simpa only [Bind.bind,Except.bind] using hi
          have address := sound.readAddress c.state buf idx field i b fld addr
            (by simpa only [hf] using heval) hl actualInit
          rw [← hf] at address
          have allowed := sound.readAllowed c.state buf i field b fld addr check.site hl actualInit
          obtain ⟨binding,hb,hdecl⟩ := binding_of_decl shape declared
          let v := fld.ty.read env.2.mem addr
          have value : fld.ty.read c.state.mem addr = v := by rw [rel.2.2.1]
          have written : c.frame.write c.state dst (fld.ty.read c.state.mem addr) =
              .ok (c.state.setCell binding.cell v) := by
            simp [value,Frame.write,hb,hdecl,typed,v,Bind.bind,Except.bind,Pure.pure,Except.pure]
          exact ⟨_,checked_load p a c address written allowed ⟨rfl,rfl⟩,rfl,
            relation_record (storeRelation_local (localEffect_setCell distinct hb hro) rel),
            agrees_record (agrees_cons agree distinct hb)⟩
        · simp [hro,typed] at run
    · simp [initialized] at run
  | store buf idx field expr check =>
    exact execStores_sound p a before lookup sound.stores c shape distinct agree rel lens run
  | checkAccess buf idx fields write check =>
    exact execStores_sound p a before lookup sound.stores c shape distinct agree rel lens run
  | _ => contradiction

#print axioms execMemory_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
