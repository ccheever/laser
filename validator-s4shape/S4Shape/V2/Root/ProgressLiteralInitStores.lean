import S4Shape.V2.Root.ProgressLiteralInit
import Validator.Showcase.LexerCore.RootInit.LevelStores

/-!
[inferred] The literal initializer writes the same two Level[0] fields. Address,
permission and immutable-region facts come from the original input contract.
-- @ref LLP 0002.003#118-s4-the-route — evaluate the quoted initialization stores with the existing checked store rules.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare Hoare.Symbolic
open RootSplit.Init (levelRegion levelRegion_member levelBuffer levelField levelAddress levelLookup)
set_option maxRecDepth 32768
set_option maxHeartbeats 600000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem literal_level_lookup (a : EntryInput) (m : Mem) (f : Frame)
    (contract : InputContract shapeProgram a m)
    (descriptor : f.buffer "levels" = .ok (RootSplit.Init.levelBuffer a)) :
    StoreLookupSound shapeProgram a f (levelLookup a) := by
  have inputF : InputContract lexerS3 a m := by rw [← input_contract_eq]; exact contract
  have nowrap : a.scratch.toNat+5793*16 ≤ 2^64 := (inputF.2.2.2.2.2.2.1 _ (levelRegion_member a)).1
  have align : a.scratch.toNat % 8 = 0 :=
    (inputF.2.2.2.2.2.2.1 _ (levelRegion_member a)).2.2
  have layout : shapeProgram.layout "Level" = .ok levelLayout := rfl
  have valid : levelLayout.valid = true := rfl
  have facts : ∀ buf i field b fld addr, levelLookup a buf i field = .ok (b,fld,addr) →
      buf = "levels" ∧ i < 5793 ∧ b = levelBuffer a ∧
      levelLayout.fields.find? (·.name == field) = some fld ∧
      addr = levelAddress a i fld.offset ∧ fld ∈ levelLayout.fields := by
    intro buf i field b fld addr run
    unfold levelLookup at run
    split at run
    next hi =>
      rcases bind_ok.mp run with ⟨found,hfound,run⟩
      have foundEq : levelLayout.fields.find? (·.name == field) = some found := by
        cases he : levelLayout.fields.find? (·.name == field) <;> simp_all [Option.toExcept]
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl,rfl⟩
      exact ⟨hi.1,hi.2,rfl,foundEq,rfl,List.mem_of_find?_eq_some foundEq⟩
    next bad => contradiction
  have bounds : ∀ i fld, i < 5793 → fld ∈ levelLayout.fields →
      fld.offset + fld.ty.bytes ≤ 16 ∧
      (levelAddress a i fld.offset).toNat = a.scratch.toNat+i*16+fld.offset := by
    intro i fld hi hf
    simp only [levelLayout,List.mem_cons,List.mem_nil_iff,or_false] at hf
    rcases hf with rfl | rfl <;>
      simp (disch := omega) [levelAddress,Ty.bytes,Width.bits,Nat.mod_eq_of_lt]
  have allowed : ∀ s buf i field b fld addr site,
      levelLookup a buf i field = .ok (b,fld,addr) →
      AccessAllowed shapeProgram a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
    intro s buf i field b fld addr site run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hsize,haddr⟩ := bounds i fld hi hmem
    refine ⟨levelRegion a,(by rw [regions_eq]; exact levelRegion_member a),rfl,rfl,nowrap,?_,?_,rfl,?_,?_⟩
    · simpa only [levelRegion,haddr] using (show a.scratch.toNat ≤ a.scratch.toNat+i*16+fld.offset by omega)
    · simpa only [levelRegion,haddr] using (show a.scratch.toNat+i*16+fld.offset+fld.ty.bytes ≤ a.scratch.toNat+5793*16 by omega)
    · change BufferRole.levels ≠ .source; decide
    · change BufferRole.levels ≠ .constant; decide
  refine ⟨?_,allowed,?_⟩
  · intro s buf idx field i b fld addr heval run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hsize,haddr⟩ := bounds i fld hi hmem
    have arange : a.scratch.toNat+i*16+fld.offset+fld.ty.bytes ≤ 2^64 := by omega
    cases hev : Showcase.FragmentV1.eval f s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      simp only [accessAddress,descriptor,levelBuffer,layout,valid,Bool.not_true,Bool.false_eq_true,↓reduceIte,
        hfind,Option.toExcept,hev,hn,Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp only [levelLayout,hi,nowrap,align,arange,decide_true,Bool.true_and,levelBuffer,levelAddress,
        show (BufferRole.levels != BufferRole.source) = true from rfl,
        show (BufferRole.levels != BufferRole.constant) = true from rfl,show ((0 : Nat) == 0) = true from rfl]
  · intro s buf i field b fld addr v run typed
    exact store_immutable_of_allowed shapeProgram a s b fld addr v default
      contract.2.2.2.2.2.2.2.1 (allowed s buf i field b fld addr default run) typed


theorem literal_level_lengths (a : EntryInput) (f : Frame) (s : State)
    (descriptor : f.buffer "levels" = .ok (levelBuffer a)) :
    ∀ name, Sound (RootSplit.Init.levelLengths a name) (Showcase.FragmentV1.eval f s (.len name)) := by
  intro name value checked
  unfold RootSplit.Init.levelLengths at checked
  split at checked
  · rename_i same
    subst name
    cases checked
    have bound : 5793 < 2^64 := by decide
    simp [Showcase.FragmentV1.eval,descriptor,levelBuffer,bound,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · cases checked

theorem literal_stores_exec (a : EntryInput) (known : Symbolic.Env) (s : State) :
    execTracked (storeAtom (levelLookup a) (RootSplit.Init.levelLengths a)) shapeRoot.locals
      (shapeRoot.params.flatMap paramNames) (RootSplit.Init.levelLengths a) (known,s) stores =
        .ok ((known,RootSplit.Init.model a s),none) := by rfl


theorem literal_stores_prefix (a : EntryInput) (m : Mem) (c : Config) (known : Symbolic.Env)
    (rest : List Task) (contract : InputContract shapeProgram a m)
    (descriptor : c.frame.buffer "levels" = .ok (levelBuffer a))
    (live : LiveFrame shapeRoot c) (agree : Symbolic.Agrees c.frame c.state known)
    (todo : c.todo = .stmt stores :: rest) :
    ∃ t, Nonempty (ReplayPrefix a c t) ∧ LiveFrame shapeRoot t ∧
      Symbolic.Agrees t.frame t.state known ∧ t.todo = rest ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      t.state.mem = (RootSplit.Init.model a c.state).mem ∧
      t.state.initialized = (RootSplit.Init.model a c.state).initialized := by
  let before := {c with todo := rest}
  obtain ⟨t,checked,frame,rel,agrees⟩ := execStores_sound shapeProgram a before (levelLookup a)
    (literal_level_lookup a m c.frame contract descriptor) before live.shape live.distinct agree
    (storeRelation_refl before _) (literal_level_lengths a c.frame c.state descriptor)
    (literal_stores_exec a known c.state)
  have restored : {c with todo := .stmt stores :: rest} = c := Split.restore_todo todo
  have path : Steps shapeProgram checked.count c t := by
    simpa only [before,restored] using checked.segment.path
  have safe : AccessSafe shapeProgram a checked.count c := by
    simpa only [before,restored] using checked.safe
  have scope : t.callers = c.callers := by cases checked.segment <;> assumption
  have pending : t.todo = rest := by cases checked.segment <;> assumption
  have localEff : CoreRules.LocalEffect c.frame (shapeRoot.params.flatMap paramNames) c.state
      {t.state with mem := c.state.mem,initialized := c.state.initialized,accesses := c.state.accesses} :=
    by simpa only [frame,before,Hoare.LocalEffect,CoreRules.LocalEffect] using rel.2.1
  have localLive := live.local
    (t := {t with state := {t.state with mem := c.state.mem,initialized := c.state.initialized,accesses := c.state.accesses}})
    frame scope localEff
  have live' : LiveFrame shapeRoot t :=
    live.after frame scope (Nat.le_of_eq localEff.1.symm) localLive.fresh
  exact ⟨t,⟨⟨checked.count,path,safe,checked.immutable⟩⟩,
    live',agrees,pending,frame,scope,rel.2.2.1,rel.2.2.2.1⟩

#print axioms literal_level_lookup
#print axioms literal_stores_exec
#print axioms literal_stores_prefix
end S4Shape.V2.RootProgress.Literal
