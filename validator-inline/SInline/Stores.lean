import SInline.Environments
import SInline.ControlLift
import SInline.Substitution
import Validator.Showcase.FragmentV1Rules.Stores

/-!
[inferred] The same checked store extension works in the callee and in its
cloned caller scope. Models carry memory, initialization and the access log;
scalar names are related independently.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain exact ordered token stores through alpha conversion.
-/
namespace SInline.Stores
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

theorem atom_map (names : Name → Name) (lookup : StoreLookup) (lengths : Name → EvalM Value)
    (s t : Hoare.Symbolic.Env × State)
    (related : Alpha.TrackedRelation names Eq s t)
    (executed : storeAtom lookup lengths s stmt = .ok (s',out)) :
    ∃ t', storeAtom lookup lengths t (Alpha.statement names id stmt) = .ok (t',out) ∧
      Alpha.TrackedRelation names Eq s' t' := by
  cases stmt with
  | store buffer index field expression check =>
    obtain ⟨vi,hi,executed⟩ := bind_ok.mp executed
    obtain ⟨i,hn,executed⟩ := bind_ok.mp executed
    obtain ⟨⟨b,fld,addr⟩,address,executed⟩ := bind_ok.mp executed
    obtain ⟨v,value,executed⟩ := bind_ok.mp executed
    by_cases typed : fld.ty.accepts v = true
    · simp only [typed,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at executed
      rcases executed with ⟨rfl,rfl⟩
      have index' := Alpha.symbolic_eval (buffers := id) related.1 (fun _ => Sound.refl _) index vi hi
      have value' := Alpha.symbolic_eval (buffers := id) related.1 (fun _ => Sound.refl _) expression v value
      refine ⟨(t.1,storedState t.2 b fld addr v check.site),?_,related.1,?_⟩
      · simp only [Alpha.statement,_root_.mapStmt,storeAtom,index',value',hn,address,
          Bind.bind,Except.bind,typed,↓reduceIte,id_eq]
        rfl
      · rw [related.2]
    · simp [typed] at executed
  | checkAccess buffer index fields write check =>
    cases fields with
    | nil => contradiction
    | cons field rest =>
      cases rest with
      | cons => contradiction
      | nil =>
        cases write with
        | false => contradiction
        | true =>
          obtain ⟨vi,hi,executed⟩ := bind_ok.mp executed
          obtain ⟨i,hn,executed⟩ := bind_ok.mp executed
          obtain ⟨⟨b,fld,addr⟩,address,executed⟩ := bind_ok.mp executed
          cases executed
          have index' := Alpha.symbolic_eval (buffers := id) related.1 (fun _ => Sound.refl _) index vi hi
          refine ⟨t,?_,related⟩
          simp only [Alpha.statement,_root_.mapStmt,storeAtom,index',hn,address,Bind.bind,Except.bind,id_eq]
          rfl
  | _ => contradiction

theorem lifted_atom_map (names : Name → Name) (lookup : StoreLookup) (lengths : Name → EvalM Value)
    (s t : Hoare.Symbolic.Env × State)
    (related : Alpha.TrackedRelation names Eq s t)
    (executed : ControlLift.lift (storeAtom lookup lengths) s stmt = .ok (s',out)) :
    ∃ t', ControlLift.lift (storeAtom lookup lengths) t (Alpha.statement names id stmt) = .ok (t',out) ∧
      Alpha.TrackedRelation names Eq s' t' := by
  obtain ⟨⟨source,exit⟩,run,executed⟩ := bind_ok.mp executed
  cases executed
  obtain ⟨target,run',related⟩ := atom_map names lookup lengths s t related run
  exact ⟨target,by simp only [ControlLift.lift,run',Bind.bind,Except.bind]; rfl,related⟩

theorem realization (p : Program) (a : EntryInput) (before : Config)
    (lookup : StoreLookup) (lengths : Name → EvalM Value) (readonly : List Name)
    (sound : StoreLookupSound p a before.frame lookup) :
    Realization p a before.callers (before.frame.bindings.map (·.decl)) readonly lengths
      (ControlLift.lift (storeAtom lookup lengths)) (StoreRelation before readonly) where
  localUpdate := storeRelation_local
  atomic := by
    intro stmt env env' out c shape distinct agree rel scope lens run
    have frame : c.frame = before.frame := rel.1
    unfold ControlLift.lift at run
    rcases bind_ok.mp run with ⟨⟨source,exit⟩,atomRun,finished⟩
    clear run
    cases finished
    cases stmt with
    | store buffer index field expression check =>
      obtain ⟨vi,hi,step1⟩ := bind_ok.mp atomRun
      obtain ⟨i,hn,step2⟩ := bind_ok.mp step1
      obtain ⟨⟨b,fld,addr⟩,address,step3⟩ := bind_ok.mp step2
      obtain ⟨v,value,step4⟩ := bind_ok.mp step3
      by_cases typed : fld.ty.accepts v = true
      · simp only [typed,↓reduceIte,Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at step4
        rcases step4 with ⟨rfl,rfl⟩
        have evaluated : (Showcase.FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i := by
          rw [eval_sound agree lens index vi hi]
          simpa only [Bind.bind,Except.bind] using hn
        have address' := sound.address c.state buffer index field i b fld addr
          (by simpa only [frame] using evaluated) address
        rw [←frame] at address'
        refine ⟨_,checked_store p a c address' (eval_sound agree lens expression v value) typed
          (sound.allowed _ _ _ _ _ _ _ _ address) (sound.immutable _ _ _ _ _ _ _ _ address typed),
          rfl,storeRelation_store rel,agree,trivial⟩
      · simp [typed] at step4
    | checkAccess buffer index fields write check =>
      cases fields with
      | nil => contradiction
      | cons field rest =>
        cases rest with
        | cons => contradiction
        | nil =>
          cases write with
          | false => contradiction
          | true =>
            obtain ⟨vi,hi,step1⟩ := bind_ok.mp atomRun
            obtain ⟨i,hn,step2⟩ := bind_ok.mp step1
            obtain ⟨⟨b,fld,addr⟩,address,step3⟩ := bind_ok.mp step2
            cases step3
            have evaluated : (Showcase.FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i := by
              rw [eval_sound agree lens index vi hi]
              simpa only [Bind.bind,Except.bind] using hn
            have address' := sound.address c.state buffer index field i b fld addr
              (by simpa only [frame] using evaluated) address
            rw [←frame] at address'
            exact ⟨c,checked_checkAccess_one p a c address',rfl,rel,agree,trivial⟩
    | _ => contradiction

#print axioms atom_map
#print axioms realization
end SInline.Stores
