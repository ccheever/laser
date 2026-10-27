import SInline.Stores
import SInline.Instances
import SInline.EmitExecution

/-!
[inferred] One emit-body execution theorem, independent of the seven caller
sites. Caller-entry work supplies snapshots and direct state aliases through
the renamed Inputs predicate; the body proof reuses V2's flat execution.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved V2 helper rather than re-proving each cloned store sequence.
-/
namespace SInline.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof

theorem body (p : Program) (a : EntryInput) (c : Config) (names : Name → Name)
    (s : LexState) (kind begin finish col available : Nat) (readonly : List Name)
    (injective : Function.Injective names)
    (writable : ∀ n, n ∉ emitProtected → names n ∉ readonly)
    (declarations : ∀ n d, flatLocals.find? (·.name == n) = some d →
      ∃ e, (c.frame.bindings.map (·.decl)).find? (·.name == names n) = some e ∧ e.ty = d.ty)
    (distinct : CellDistinct c.frame)
    (inputs : Inputs c (Alpha.renameEnv names (emitEnv kind begin finish col s)))
    (lookup : StoreLookupSound p a c.frame (tokenLookup a))
    (lengths : ∀ n, Sound (tokenLengths a n) (Showcase.FragmentV1.eval c.frame c.state (.len n)))
    (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final,
      Checked p a (_root_.returnsTo [] (Alpha.statement names id flatCode) .skip) c .normal [] final ∧
      final.frame = c.frame ∧
      (∀ n ∈ readonly, final.frame.read final.state n = c.frame.read c.state n) ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      final.state.accesses = (flatModel a c.state s kind begin finish col).accesses ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989" |>.map
        fun (n,v) => (names n,v)) := by
  obtain ⟨env,executed,envInputs⟩ := source_execution a c.state s kind begin finish col available bounds
  let sourceAtom := Emit.sourceAtom a
  have mapping : Alpha.ExecutionMap names id flatLocals (c.frame.bindings.map (·.decl))
      emitProtected readonly (tokenLengths a) (tokenLengths a) sourceAtom sourceAtom (Alpha.TrackedRelation names Eq) :=
    Alpha.executionMap injective (fun _ => .refl _) declarations writable
      (fun s t stmt s' out related run => Stores.lifted_atom_map names (tokenLookup a) (tokenLengths a) s t related run)
  obtain ⟨after,resultEnv,final,related,assigned,checked,frame,model,agree⟩ := body_substitution mapping
    flatCode [] (emitEnv kind begin finish col s,c.state)
    (env,flatModel a c.state s kind begin finish col)
    (Alpha.renameEnv names (emitEnv kind begin finish col s),c.state) []
    ⟨Alpha.renameEnv_related names injective _,rfl⟩ executed (by decide)
    (by simp [Cps.supported,Alpha.statement,_root_.mapStmt,flatCode,block]) (noReturn a) (fun after _ => ⟨after.1,rfl⟩) p a c
    (StoreRelation c readonly) (Stores.realization p a c (tokenLookup a) (tokenLengths a) readonly lookup)
    rfl distinct (agrees_of_inputs inputs) (storeRelation_refl c readonly) lengths
  have resultEnvEq : resultEnv = after.1 := by
    simpa only [Cps.writeResults,Except.ok.injEq] using assigned.symm
  subst resultEnv
  refine ⟨final,checked,frame,?_,?_,?_,?_,?_⟩
  · intro n hn
    have protectedProof := model.2.1.2.2.2.2.2 n hn
    simpa only [Frame.read,model.1] using protectedProof
  · exact model.2.2.1.trans (congrArg State.mem related.2).symm
  · exact model.2.2.2.1.trans (congrArg State.initialized related.2).symm
  · exact model.2.2.2.2.trans (congrArg State.accesses related.2).symm
  · intro pair member
    obtain ⟨⟨n,v⟩,sourceMember,rfl⟩ := List.mem_map.mp member
    exact agree _ _ (related.1 n v (envInputs (n,v) sourceMember))

#print axioms body
end SInline.Emit
