import Validator.Showcase.LexerCore.RootStructural.Syntax
import Validator.Showcase.LexerLeaf.Simple.TokenStores
import Validator.Showcase.LexerCore.MemoryFacts

/-! [inferred] The root's Level attribute writes instantiate C1's generic store rules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — real permissions and immutable bytes at root stores.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config}
def levelRegion (a : EntryInput) : Region := ⟨"levels",.levels,a.scratch,5793*16,8,true⟩
def levelBuffer (a : EntryInput) : Buffer := ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩
def attrField : Field := ⟨"attributes",8,.bool⟩
def levelAddress (a : EntryInput) (i off : Nat) : Addr := BitVec.ofNat 64 (a.scratch.toNat+i*16+off)

theorem levelRegion_member (a : EntryInput) : levelRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self))
theorem level_nowrap (h : RootBuffers a c) : (levelRegion a).NoWrap :=
  (h.1.1.2.2.2.2.2.2.1 _ (levelRegion_member a)).1

theorem level_buffer (h : RootBuffers a c) : c.frame.buffer "levels" = .ok (levelBuffer a) := by
  simp only [Frame.buffer,h.2,entryBuffers,lexerS3,LaserFragment.program,List.find?_append]
  rfl

def levelLengths (name : Name) : EvalM Value :=
  if name = "levels" then .ok (u64 5793) else .error "not a level descriptor"
theorem level_lengths (h : RootBuffers a c) (name : Name) :
    Symbolic.Sound (levelLengths name) (FragmentV1.eval c.frame c.state (.len name)) := by
  intro v hv
  unfold levelLengths at hv
  split at hv
  next hn =>
    subst name
    cases hv
    simp [FragmentV1.eval,level_buffer h,levelBuffer,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next hn => contradiction

def attrLookup (a : EntryInput) (buf : Name) (i : Nat) (field : Name) :
    EvalM (Buffer × Field × Addr) :=
  if buf = "levels" ∧ i < 5793 ∧ field = "attributes" then
    .ok (levelBuffer a,attrField,levelAddress a i 8)
  else .error "not a valid level attribute store"

theorem attr_lookup_sound (h : RootBuffers a c) : StoreLookupSound lexerS3 a c.frame (attrLookup a) := by
  have nowrap : a.scratch.toNat+5793*16 ≤ 2^64 := level_nowrap h
  have align : a.scratch.toNat % 8 = 0 :=
    (h.1.1.2.2.2.2.2.2.1 _ (levelRegion_member a)).2.2
  have facts : ∀ buf i field b fld addr, attrLookup a buf i field = .ok (b,fld,addr) →
      buf = "levels" ∧ i < 5793 ∧ field = "attributes" ∧ b = levelBuffer a ∧
      fld = attrField ∧ addr = levelAddress a i 8 := by
    intro buf i field b fld addr run
    unfold attrLookup at run
    split at run
    next hi =>
      cases run
      exact ⟨hi.1,hi.2.1,hi.2.2,rfl,rfl,rfl⟩
    next hi => contradiction
  have allowed : ∀ s buf i field b fld addr site,
      attrLookup a buf i field = .ok (b,fld,addr) →
      AccessAllowed lexerS3 a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
    intro s buf i field b fld addr site run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,rfl,rfl,rfl⟩
    have addr : (levelAddress a i 8).toNat = a.scratch.toNat+i*16+8 := by
      simp [levelAddress,Nat.mod_eq_of_lt (show a.scratch.toNat+i*16+8 < 2^64 by omega)]
    refine ⟨levelRegion a,levelRegion_member a,rfl,rfl,nowrap,?_,?_,rfl,by change BufferRole.levels ≠ .source; decide,by change BufferRole.levels ≠ .constant; decide⟩
    · change a.scratch.toNat ≤ (levelAddress a i 8).toNat
      rw [addr]; omega
    · change (levelAddress a i 8).toNat+1 ≤ a.scratch.toNat+5793*16
      rw [addr]; omega
  refine ⟨?_,allowed,?_⟩
  · intro s buf idx field i b fld addr heval run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,rfl,rfl,rfl⟩
    cases hev : FragmentV1.eval c.frame s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      have layout : lexerS3.layout "Level" = .ok levelLayout := rfl
      simp only [accessAddress,level_buffer h,levelBuffer,layout,show levelLayout.valid = true from rfl,
        Bool.not_true,Bool.false_eq_true,↓reduceIte,
        show levelLayout.fields.find? (·.name == "attributes") = some attrField from rfl,
        Option.toExcept,hev,hn,Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp (disch := omega) [levelBuffer,levelLayout,attrField,hi,nowrap,align,levelAddress,Ty.bytes,
        show (BufferRole.levels != BufferRole.source) = true from rfl,
        show (BufferRole.levels != BufferRole.constant) = true from rfl]
      omega
  · intro s buf i field b fld addr v run typed
    exact store_immutable_of_allowed lexerS3 a s b fld addr v default
      h.1.1.2.2.2.2.2.2.2.1 (allowed s buf i field b fld addr default run) typed

#print axioms attr_lookup_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
