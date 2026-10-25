import Validator.Showcase.LexerLeaf.Simple.MemoryCommon
import Validator.Showcase.FragmentV1Rules.StoreMemory

/-!
[inferred] The concrete Token descriptor instantiates the reusable write rules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — token writes use allocated output storage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def tokenRegion (a : EntryInput) : Region := ⟨"toks",.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
def tokenBuffer (a : EntryInput) : Buffer := ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩
def tokenAddress (a : EntryInput) (i off : Nat) : Addr := BitVec.ofNat 64 (a.tokens.toNat+i*16+off)
def tokenField (name : Name) (off : Nat) : Field := ⟨name,off,.int .w32 .unsigned⟩

theorem tokenRegion_member (a : EntryInput) : tokenRegion a ∈ entryRegions lexerS3 a :=
  List.mem_cons_of_mem _ List.mem_cons_self

theorem token_nowrap (h : Tokens a c) : (tokenRegion a).NoWrap :=
  (h.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).1

def tokenLengths (a : EntryInput) (name : Name) : EvalM Value :=
  if name = "toks" then .ok (u64 a.tokenCapacity) else .error "not token descriptor"

theorem token_lengths (h : Tokens a c) (name : Name) :
    Sound (tokenLengths a name) (FragmentV1.eval c.frame c.state (.len name)) := by
  intro v hv
  unfold tokenLengths at hv
  split at hv
  next hn =>
    subst name
    cases hv
    have cap : a.tokenCapacity < 2^64 := by have hc := h.1.1.2.2.1; omega
    simp [FragmentV1.eval,h.2,cap,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next hn => contradiction

def tokenLookup (a : EntryInput) (buf : Name) (i : Nat) (field : Name) : EvalM (Buffer × Field × Addr) := do
  if buf = "toks" ∧ i < a.tokenCapacity then
    let fld ← (tokenLayout.fields.find? (·.name == field)).toExcept "not a token field"
    pure (tokenBuffer a,fld,tokenAddress a i fld.offset)
  else throw "symbolic token store outside allocation"

theorem token_lookup_sound (h : Tokens a before) : StoreLookupSound lexerS3 a before.frame (tokenLookup a) := by
  have nowrap : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64 := token_nowrap h
  have align : a.tokens.toNat % 4 = 0 :=
    (h.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2
  have layout : lexerS3.layout "Token" = .ok tokenLayout := rfl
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
      AccessAllowed lexerS3 a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
    intro s buf i field b fld addr site run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hoff,hbytes,haddr⟩ := bounds i fld hi hmem
    refine ⟨tokenRegion a,tokenRegion_member a,rfl,rfl,nowrap,?_,?_,rfl,?_,?_⟩
    · simpa only [tokenRegion,haddr] using (show a.tokens.toNat ≤ a.tokens.toNat+i*16+fld.offset by omega)
    · simpa only [tokenRegion,haddr,hbytes] using (show a.tokens.toNat+i*16+fld.offset+4 ≤ a.tokens.toNat+a.tokenCapacity*16 by omega)
    · change BufferRole.tokens ≠ .source; decide
    · change BufferRole.tokens ≠ .constant; decide
  refine ⟨?_,allowed,?_⟩
  · intro s buf idx field i b fld addr heval run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hoff,hbytes,haddr⟩ := bounds i fld hi hmem
    have arange : a.tokens.toNat+i*16+fld.offset+fld.ty.bytes ≤ 2^64 := by omega
    cases hev : FragmentV1.eval before.frame s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      simp only [accessAddress,h.2,layout,valid,Bool.not_true,Bool.false_eq_true,↓reduceIte,
        hfind,Option.toExcept,hev,hn,Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp only [tokenLayout,hi,nowrap,align,arange,decide_true,Bool.true_and,tokenBuffer,tokenAddress,
        show (BufferRole.tokens != BufferRole.source) = true from rfl,
        show (BufferRole.tokens != BufferRole.constant) = true from rfl,show ((0 : Nat) == 0) = true from rfl]
  · intro s buf i field b fld addr v run typed
    exact store_immutable_of_allowed lexerS3 a s b fld addr v default
      h.1.1.2.2.2.2.2.2.2.1 (allowed s buf i field b fld addr default run) typed

#print axioms token_lookup_sound
end Validator.Showcase.FragmentV1.Lexer.Simple
