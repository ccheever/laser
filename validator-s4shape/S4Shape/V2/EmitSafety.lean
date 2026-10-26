import S4Shape.V2.Local
import S4Shape.V2.Boundary
import Validator.Showcase.LexerLeaf.Simple.TokenStores

-- @ref LLP 0002.003#118-s4-the-route — prove variant writes safe directly for its own regions and immutable pools.
namespace S4Shape.V2.EmitProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def VTokens (a : EntryInput) (c : Config) : Prop :=
  InputContract shapeProgram a c.state.mem ∧ c.frame.buffer "toks" = .ok (tokenBuffer a)

theorem shape_tokens_name : shapeProgram.entry.tokens = "toks" := by snapshot_rfl

theorem shape_token_layout : shapeProgram.layout "Token" = .ok tokenLayout := by snapshot_rfl

theorem token_member_v (a : EntryInput) : tokenRegion a ∈ entryRegions shapeProgram a := by
  apply List.mem_append_left
  simp only [entryRegions, shape_tokens_name, tokenRegion]
  exact List.mem_cons_of_mem _ List.mem_cons_self

theorem token_nowrap_v (h : VTokens a c) : (tokenRegion a).NoWrap :=
  (h.1.2.2.2.2.2.2.1 _ (token_member_v a)).1

theorem token_lengths_v (h : VTokens a c) (name : Name) :
    Sound (tokenLengths a name) (Validator.Showcase.FragmentV1.eval c.frame c.state (.len name)) := by
  intro v hv
  unfold tokenLengths at hv
  split at hv
  next hn =>
    subst name
    cases hv
    have cap : a.tokenCapacity < 2^64 := by have hc := h.1.2.2.1; omega
    simp [Validator.Showcase.FragmentV1.eval,h.2,tokenBuffer,cap,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next hn => contradiction

theorem token_lookup_v (h : VTokens a before) : StoreLookupSound shapeProgram a before.frame (tokenLookup a) := by
  have nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := token_nowrap_v h
  have align : a.tokens.toNat % 4 = 0 :=
    (h.1.2.2.2.2.2.2.1 _ (token_member_v a)).2.2
  have layout : shapeProgram.layout "Token" = .ok tokenLayout := shape_token_layout
  have valid : tokenLayout.valid = true := rfl
  have facts : ∀ buf i field b fld addr, tokenLookup a buf i field = .ok (b,fld,addr) →
      buf = "toks" ∧ i < a.tokenCapacity ∧ b = tokenBuffer a ∧
      tokenLayout.fields.find? (·.name == field) = some fld ∧
      addr = tokenAddress a i fld.offset ∧ fld ∈ tokenLayout.fields := by
    intro buf i field b fld addr run
    unfold tokenLookup at run
    split at run
    next hi =>
      rcases bind_ok.mp run with ⟨found,hfound,run⟩
      have foundEq : tokenLayout.fields.find? (·.name == field) = some found := by
        cases he : tokenLayout.fields.find? (·.name == field) <;> simp_all [Option.toExcept]
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl,rfl⟩
      exact ⟨hi.1,hi.2,rfl,foundEq,rfl,List.mem_of_find?_eq_some foundEq⟩
    next bad => contradiction
  have bounds : ∀ i fld, i < a.tokenCapacity → fld ∈ tokenLayout.fields →
      fld.offset ≤ 12 ∧ fld.ty.bytes = 4 ∧
      (tokenAddress a i fld.offset).toNat = a.tokens.toNat+i*16+fld.offset := by
    intro i fld hi hf
    simp only [tokenLayout,List.mem_cons,List.mem_nil_iff,or_false] at hf
    rcases hf with rfl | rfl | rfl | rfl <;>
      simp (disch := omega) [tokenAddress,Ty.bytes,Width.bits,Nat.mod_eq_of_lt]
  have allowed : ∀ s buf i field b fld addr site,
      tokenLookup a buf i field = .ok (b,fld,addr) →
      AccessAllowed shapeProgram a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
    intro s buf i field b fld addr site run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hoff,hbytes,haddr⟩ := bounds i fld hi hmem
    refine ⟨tokenRegion a,token_member_v a,rfl,rfl,nowrap,?_,?_,rfl,?_,?_⟩
    · simpa only [tokenRegion,haddr] using (show a.tokens.toNat ≤ a.tokens.toNat+i*16+fld.offset by omega)
    · simpa only [tokenRegion,haddr,hbytes] using (show a.tokens.toNat+i*16+fld.offset+4 ≤ a.tokens.toNat+a.tokenCapacity*16 by omega)
    · change BufferRole.tokens ≠ .source; decide
    · change BufferRole.tokens ≠ .constant; decide
  refine ⟨?_,allowed,?_⟩
  · intro s buf idx field i b fld addr heval run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hoff,hbytes,haddr⟩ := bounds i fld hi hmem
    have arange : a.tokens.toNat+i*16+fld.offset+fld.ty.bytes ≤ 2^64 := by omega
    cases hev : Validator.Showcase.FragmentV1.eval before.frame s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      simp only [accessAddress,h.2,tokenBuffer,layout,valid,Bool.not_true,Bool.false_eq_true,↓reduceIte,
        hfind,Option.toExcept,hev,hn,Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp only [tokenLayout,hi,nowrap,align,arange,decide_true,Bool.true_and,tokenBuffer,tokenAddress,
        show (BufferRole.tokens != BufferRole.source) = true from rfl,
        show (BufferRole.tokens != BufferRole.constant) = true from rfl,show ((0 : Nat) == 0) = true from rfl]
  · intro s buf i field b fld addr v run typed
    exact store_immutable_of_allowed shapeProgram a s b fld addr v default
      h.1.2.2.2.2.2.2.2.1 (allowed s buf i field b fld addr default run) typed


#print axioms token_lookup_v
end S4Shape.V2.EmitProof
