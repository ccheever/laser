import Validator.Showcase.LexerCore.RootInit.EntryFacts
import Validator.Showcase.LexerLeaf.Simple.MemoryCommon
import Validator.Showcase.FragmentV1Rules.StoreMemory

/-!
[inferred] The concrete Level descriptor instantiates the reusable write rules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — level writes use allocated output storage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def levelRegion (a : EntryInput) : Region := ⟨"levels",.levels,a.scratch,5793*16,8,true⟩
def levelBuffer (a : EntryInput) : Buffer := ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩
def levelAddress (a : EntryInput) (i off : Nat) : Addr := BitVec.ofNat 64 (a.scratch.toNat+i*16+off)
def levelField (name : Name) (off : Nat) : Field := ⟨name,off,if off = 0 then .int .w64 .unsigned .size else .bool⟩

theorem levelRegion_member (a : EntryInput) : levelRegion a ∈ entryRegions lexerS3 a :=
  List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self))

theorem level_nowrap (h : RootBuffers a c) : (levelRegion a).NoWrap :=
  (h.1.1.2.2.2.2.2.2.1 _ (levelRegion_member a)).1

def levelLengths (a : EntryInput) (name : Name) : EvalM Value :=
  if name = "levels" then .ok (u64 5793) else .error "not level descriptor"

theorem level_buffer (h : RootBuffers a c) : c.frame.buffer "levels" = .ok (levelBuffer a) := by
  simp only [Frame.buffer,h.2,entryBuffers]
  rfl

theorem level_lengths (h : RootBuffers a c) (name : Name) :
    Sound (levelLengths a name) (FragmentV1.eval c.frame c.state (.len name)) := by
  intro v hv
  unfold levelLengths at hv
  split at hv
  next hn =>
    subst name
    cases hv
    have cap : 5793 < 2^64 := by decide
    simp [FragmentV1.eval,level_buffer h,levelBuffer,cap,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next hn => contradiction

def levelLookup (a : EntryInput) (buf : Name) (i : Nat) (field : Name) : EvalM (Buffer × Field × Addr) := do
  if buf = "levels" ∧ i < 5793 then
    let fld ← (levelLayout.fields.find? (·.name == field)).toExcept "not a level field"
    pure (levelBuffer a,fld,levelAddress a i fld.offset)
  else throw "symbolic level store outside allocation"

theorem level_lookup_sound (h : RootBuffers a before) : StoreLookupSound lexerS3 a before.frame (levelLookup a) := by
  have nowrap : a.scratch.toNat+5793*16 ≤ 2^64 := level_nowrap h
  have align : a.scratch.toNat % 8 = 0 :=
    (h.1.1.2.2.2.2.2.2.1 _ (levelRegion_member a)).2.2
  have layout : lexerS3.layout "Level" = .ok levelLayout := rfl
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
      AccessAllowed lexerS3 a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
    intro s buf i field b fld addr site run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hsize,haddr⟩ := bounds i fld hi hmem
    refine ⟨levelRegion a,levelRegion_member a,rfl,rfl,nowrap,?_,?_,rfl,?_,?_⟩
    · simpa only [levelRegion,haddr] using (show a.scratch.toNat ≤ a.scratch.toNat+i*16+fld.offset by omega)
    · simpa only [levelRegion,haddr] using (show a.scratch.toNat+i*16+fld.offset+fld.ty.bytes ≤ a.scratch.toNat+5793*16 by omega)
    · change BufferRole.levels ≠ .source; decide
    · change BufferRole.levels ≠ .constant; decide
  refine ⟨?_,allowed,?_⟩
  · intro s buf idx field i b fld addr heval run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨hsize,haddr⟩ := bounds i fld hi hmem
    have arange : a.scratch.toNat+i*16+fld.offset+fld.ty.bytes ≤ 2^64 := by omega
    cases hev : FragmentV1.eval before.frame s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      simp only [accessAddress,level_buffer h,levelBuffer,layout,valid,Bool.not_true,Bool.false_eq_true,↓reduceIte,
        hfind,Option.toExcept,hev,hn,Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp only [levelLayout,hi,nowrap,align,arange,decide_true,Bool.true_and,levelBuffer,levelAddress,
        show (BufferRole.levels != BufferRole.source) = true from rfl,
        show (BufferRole.levels != BufferRole.constant) = true from rfl,show ((0 : Nat) == 0) = true from rfl]
  · intro s buf i field b fld addr v run typed
    exact store_immutable_of_allowed lexerS3 a s b fld addr v default
      h.1.1.2.2.2.2.2.2.2.1 (allowed s buf i field b fld addr default run) typed

#print axioms level_lookup_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Init
