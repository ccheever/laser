import SInline.CallSubstitution
import SInline.Arguments
import SInline.Stores
import SInline.Instances
import SInline.EmitExecution

/-!
[inferred] One complete emit-call execution theorem, independent of the seven caller
sites. The entry proof derives renamed inputs from actual snapshot assignments and direct aliases; the body proof reuses V2's flat execution.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved V2 helper rather than re-proving each cloned store sequence.
-/
namespace SInline.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof

def parameters (kind begin finish col : Nat) : Hoare.Symbolic.Env :=
  [("kind@937",u32 kind),("begin@948",u64 begin),("end@961",u64 finish),("col@972",u64 col)]

theorem with_snapshots (p : Program) (a : EntryInput) (c : Config) (names : Name → Name)
    (s : LexState) (kind begin finish col available : Nat) (readonly : List Name)
    (injective : Function.Injective names)
    (writable : ∀ n, n ∉ emitProtected → names n ∉ readonly)
    (declarations : ∀ n d, flatLocals.find? (·.name == n) = some d →
      ∃ e, (c.frame.bindings.map (·.decl)).find? (·.name == names n) = some e ∧ e.ty = d.ty)
    (distinct : CellDistinct c.frame)
    (items : List Snapshots.Item)
    (fresh : ∀ i ∈ items, ∀ n ∈ ReadSupport.used i.expression, n ∉ items.map (·.name))
    (unique : (items.map (·.name)).Nodup)
    (values : ∀ i ∈ items, Showcase.FragmentV1.eval c.frame c.state i.expression = .ok i.value)
    (typed : ∀ i ∈ items, ∃ binding, c.frame.binding i.name = .ok binding ∧ binding.decl.ty.accepts i.value = true)
    (parameterValues : items.map (fun i => (i.name,i.value)) = Alpha.renameEnv names (parameters kind begin finish col))
    (stateFresh : ∀ pair ∈ Alpha.renameEnv names (s.values "s@989"), pair.1 ∉ items.map (·.name))
    (stateInputs : Inputs c (Alpha.renameEnv names (s.values "s@989")))
    (protectedFresh : ∀ n ∈ readonly, n ∉ items.map (·.name))
    (lookup : StoreLookupSound p a c.frame (tokenLookup a))
    (lengths : ∀ n, Sound (tokenLengths a n) (Showcase.FragmentV1.eval c.frame c.state (.len n)))
    (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final,
      Checked p a (callCode items (_root_.returnsTo [] (Alpha.statement names id flatCode) .skip)) c .normal [] final ∧
      final.frame = c.frame ∧
      (∀ n ∈ readonly, final.frame.read final.state n = c.frame.read c.state n) ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      final.state.accesses = (flatModel a c.state s kind begin finish col).accesses ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989" |>.map
        fun (n,v) => (names n,v)) ∧ StoreRelation c readonly final.frame final.state (flatModel a c.state s kind begin finish col) := by
  obtain ⟨env,executed,envInputs⟩ := source_execution a c.state s kind begin finish col available bounds
  let sourceAtom := Emit.sourceAtom a
  have mapping : Alpha.ExecutionMap names id flatLocals (c.frame.bindings.map (·.decl))
      emitProtected readonly (tokenLengths a) (tokenLengths a) sourceAtom sourceAtom (Alpha.TrackedRelation names Eq) :=
    Alpha.executionMap injective (fun _ => .refl _) declarations writable
      (fun s t stmt s' out related run => Stores.lifted_atom_map names (tokenLookup a) (tokenLengths a) s t related run)
  have entry : ∀ d : Config, d.frame = c.frame →
      (∀ i ∈ items, d.frame.read d.state i.name = .ok i.value) →
      (∀ n, n ∉ items.map (·.name) → d.frame.read d.state n = c.frame.read c.state n) →
      d.state.mem = c.state.mem → d.state.initialized = c.state.initialized →
      d.state.accesses = c.state.accesses → LocalEffect c.frame [] c.state d.state →
      ∃ prepared, Alpha.TrackedRelation names Eq (emitEnv kind begin finish col s,c.state) prepared ∧
        Agrees d.frame d.state prepared.1 ∧ StoreRelation c readonly d.frame d.state prepared.2 ∧
        ∀ n, Sound (tokenLengths a n) (Showcase.FragmentV1.eval d.frame d.state (.len n)) := by
    intro d frame assigned kept _memory _initialized _accesses effect
    have inputs := Arguments.inputs_after c d items _ _ assigned kept parameterValues stateFresh stateInputs
    have effectReadonly : LocalEffect c.frame readonly c.state d.state :=
      ⟨effect.1,effect.2.1,effect.2.2.1,effect.2.2.2.1,effect.2.2.2.2.1,
        fun n hn => by simpa only [frame] using kept n (protectedFresh n hn)⟩
    refine ⟨(Alpha.renameEnv names (emitEnv kind begin finish col s),c.state),
      ⟨Alpha.renameEnv_related names injective _,rfl⟩,?_,?_,?_⟩
    · simpa only [parameters,emitEnv,Alpha.renameEnv,List.map_append] using agrees_of_inputs inputs
    · simpa only [frame] using storeRelation_local effectReadonly (storeRelation_refl c readonly)
    · simpa only [Showcase.FragmentV1.eval,frame] using lengths
  obtain ⟨after,resultEnv,final,related,assigned,checked,frame,model,agree⟩ := call_substitution mapping
    flatCode [] (emitEnv kind begin finish col s,c.state)
    (env,flatModel a c.state s kind begin finish col) [] executed (by decide)
    (by simp [Cps.supported,Alpha.statement,_root_.mapStmt,flatCode,block]) (noReturn a)
    (fun after _ => ⟨after.1,rfl⟩) p a c (StoreRelation c readonly)
    (Stores.realization p a c (tokenLookup a) (tokenLengths a) readonly lookup) rfl distinct
    items fresh unique values typed entry
  have resultEnvEq : resultEnv = after.1 := by
    simpa only [Cps.writeResults,Except.ok.injEq] using assigned.symm
  subst resultEnv
  refine ⟨final,checked,frame,?_,?_,?_,?_,?_,?_⟩
  · intro n hn
    have protectedProof := model.2.1.2.2.2.2.2 n hn
    simpa only [Frame.read,model.1] using protectedProof
  · exact model.2.2.1.trans (congrArg State.mem related.2).symm
  · exact model.2.2.2.1.trans (congrArg State.initialized related.2).symm
  · exact model.2.2.2.2.trans (congrArg State.accesses related.2).symm
  · intro pair member
    obtain ⟨⟨n,v⟩,sourceMember,rfl⟩ := List.mem_map.mp member
    exact agree _ _ (related.1 n v (envInputs (n,v) sourceMember))
  · rw [←related.2] at model
    exact model

#print axioms with_snapshots
end SInline.Emit
