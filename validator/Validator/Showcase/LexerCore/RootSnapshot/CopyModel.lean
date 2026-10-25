import Validator.Showcase.LexerCore.RootSnapshot.Levels
import Validator.Showcase.LexerCore.RootSnapshot.CopyCode
import Validator.Showcase.LexerCore.RootStructural.AttributeChecks

/-! [inferred] Concrete byte model for one frozen live-to-saved copy iteration.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — copy exactly eight indent bytes and one attribute byte.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config}

def copyLookup (a : EntryInput) (buf : Name) (i : Nat) (field : Name) : EvalM (Buffer × Field × Addr) :=
  if buf = "levels" then levelLookup a false buf i field else levelLookup a true buf i field

theorem copy_lookup_sound (h : RootBuffers a c) : StoreLookupSound lexerS3 a c.frame (copyLookup a) := by
  have live := level_lookup_sound h false
  have saved := level_lookup_sound h true
  refine ⟨?_,?_,?_⟩
  · intro s buf idx field i b fld addr heval run
    unfold copyLookup at run
    split at run
    · exact live.address s buf idx field i b fld addr heval run
    · exact saved.address s buf idx field i b fld addr heval run
  · intro s buf i field b fld addr site run
    unfold copyLookup at run
    split at run
    · exact live.allowed s buf i field b fld addr site run
    · exact saved.allowed s buf i field b fld addr site run
  · intro s buf i field b fld addr v run typed
    unfold copyLookup at run
    split at run
    · exact live.immutable s buf i field b fld addr v run typed
    · exact saved.immutable s buf i field b fld addr v run typed

def copyLengths (name : Name) : EvalM Value :=
  if name = "levels" ∨ name = "saved" then .ok (u64 5793) else .error "not a copy descriptor"

theorem copy_lengths (h : RootBuffers a c) (name : Name) :
    Sound (copyLengths name) (FragmentV1.eval c.frame c.state (.len name)) := by
  intro value run
  unfold copyLengths at run
  split at run
  next names =>
    rcases names with rfl | rfl
    · cases run
      have buffer : c.frame.buffer "levels" = .ok (levelBuffer a false) := level_buffer h false
      simp [FragmentV1.eval,buffer,levelBuffer,levelName,levelBase,u64,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
    · cases run
      have buffer : c.frame.buffer "saved" = .ok (levelBuffer a true) := level_buffer h true
      simp [FragmentV1.eval,buffer,levelBuffer,levelName,levelBase,u64,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
  next names => contradiction

def indentField : Field := ⟨"indent",0,.int .w64 .unsigned .size⟩
def attrField : Field := ⟨"attributes",8,.bool⟩
def copyIndent (a : EntryInput) (model : State) (i : Nat) : State :=
  storedState (recordAccess model (levelBuffer a false) indentField (levelAddress a false i 0) false ⟨"lexer.lsr",245,25,[]⟩)
    (levelBuffer a true) indentField (levelAddress a true i 0)
    (indentField.ty.read model.mem (levelAddress a false i 0)) ⟨"lexer.lsr",245,7,[]⟩
def copyModel (a : EntryInput) (model : State) (i : Nat) : State :=
  let first := copyIndent a model i
  storedState (recordAccess first (levelBuffer a false) attrField (levelAddress a false i 8) false ⟨"lexer.lsr",246,29,[]⟩)
    (levelBuffer a true) attrField (levelAddress a true i 8)
    (attrField.ty.read first.mem (levelAddress a false i 8)) ⟨"lexer.lsr",246,7,[]⟩

def CopyWrites (a : EntryInput) (i : Nat) : Addr → Prop := ByteRange (savedBase a) (16*i) 9

theorem ByteEffect.read (writes : Addr → Prop) (s : State) (b : Buffer) (fld : Field) (addr : Addr) (site : Site) :
    ByteEffect writes s (recordAccess s b fld addr false site) := by
  exact ⟨fun _ _ => ⟨rfl,rfl⟩,fun _ h => h,[⟨b.region,b.role,false,addr,fld.ty.bytes,site⟩],rfl,
    by intro e he hw; simp only [List.mem_singleton] at he; subst e; contradiction⟩

theorem level_address_nat (nowrap : (levelRegion a saved).NoWrap) (inside : i < 5793) (offBound : off < 16) :
    (levelAddress a saved i off).toNat = (levelBase a saved).toNat+i*16+off := by
  have hn : (levelBase a saved).toNat+5793*16 ≤ 2^64 := nowrap
  exact Nat.mod_eq_of_lt (by omega)

theorem copyModel_effect (h : RootBuffers a c) (model : State) (i : Nat) (inside : i < 5793) :
    ByteEffect (CopyWrites a i) model (copyModel a model i) := by
  have nowrap := level_nowrap h true
  have hn : (savedBase a).toNat+5793*16 ≤ 2^64 := nowrap
  have one : ∀ (s : State) fld (v : Value) site, fld ∈ levelLayout.fields → fld.ty.accepts v = true →
      ByteEffect (CopyWrites a i) s (storedState s (levelBuffer a true) fld (levelAddress a true i fld.offset) v site) := by
    intro s fld v site member typed
    have fieldBounds : fld.offset+fld.ty.bytes ≤ 9 ∧ fld.offset < 16 := by
      simp only [levelLayout,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> decide
    have addr := level_address_nat nowrap inside fieldBounds.2
    apply ByteEffect.store s _ _ _ _ _ typed
    · rw [addr]
      change (savedBase a).toNat+i*16+fld.offset+fld.ty.bytes ≤ 2^64
      omega
    · intro x lower upper
      unfold CopyWrites ByteRange
      rw [addr] at lower upper
      change (savedBase a).toNat+i*16+fld.offset ≤ x.toNat at lower
      change x.toNat < (savedBase a).toNat+i*16+fld.offset+fld.ty.bytes at upper
      constructor <;> omega
  exact (ByteEffect.read _ _ _ _ _ _).trans ((one _ indentField _ _ (by simp [levelLayout,indentField]) rfl).trans
    ((ByteEffect.read _ _ _ _ _ _).trans (one _ attrField _ _ (by simp [levelLayout,attrField]) rfl)))

#print axioms copyModel_effect
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
