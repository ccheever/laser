import Validator.Showcase.LexerCore.RootSnapshot.ReadStore
import Validator.Showcase.LexerCore.RootStructural.Emission
import Validator.Showcase.LexerCore.RootStructural.Memory

/-! [inferred] Exact live/saved Level descriptors instantiate the generic record rules.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the two disjoint charged-stack partitions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config}

def levelName (saved : Bool) : Name := if saved then "saved" else "levels"
def levelBase (a : EntryInput) (saved : Bool) : Addr := if saved then savedBase a else a.scratch
def levelRegion (a : EntryInput) (saved : Bool) : Region :=
  ⟨levelName saved,if saved then .saved else .levels,levelBase a saved,5793*16,8,true⟩
def levelBuffer (a : EntryInput) (saved : Bool) : Buffer :=
  ⟨levelName saved,levelName saved,if saved then .saved else .levels,levelBase a saved,5793,"Level",true⟩
def levelAddress (a : EntryInput) (saved : Bool) (i off : Nat) : Addr :=
  BitVec.ofNat 64 ((levelBase a saved).toNat+i*16+off)

theorem levelRegion_member (a : EntryInput) (saved : Bool) : levelRegion a saved ∈ entryRegions lexerS3 a := by
  cases saved
  · exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self))
  · exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self)))

theorem level_nowrap (h : RootBuffers a c) (saved : Bool) : (levelRegion a saved).NoWrap :=
  (h.1.1.2.2.2.2.2.2.1 _ (levelRegion_member a saved)).1

theorem level_buffer (h : RootBuffers a c) (saved : Bool) : c.frame.buffer (levelName saved) = .ok (levelBuffer a saved) := by
  cases saved <;> simp only [levelName,levelBuffer,levelBase,Bool.false_eq_true,Bool.true_eq,↓reduceIte,
    Frame.buffer,h.2,entryBuffers,lexerS3,LaserFragment.program,List.find?_append]
  all_goals rfl

def levelLookup (a : EntryInput) (saved : Bool) (buf : Name) (i : Nat) (field : Name) : EvalM (Buffer × Field × Addr) := do
  if buf = levelName saved ∧ i < 5793 then
    let fld ← (levelLayout.fields.find? (·.name == field)).toExcept "not a Level field"
    pure (levelBuffer a saved,fld,levelAddress a saved i fld.offset)
  else throw "symbolic Level index outside allocation"

theorem level_lookup_sound (h : RootBuffers a c) (saved : Bool) :
    StoreLookupSound lexerS3 a c.frame (levelLookup a saved) := by
  have nowrap : (levelBase a saved).toNat+5793*16 ≤ 2^64 := level_nowrap h saved
  have align : (levelBase a saved).toNat % 8 = 0 :=
    (h.1.1.2.2.2.2.2.2.1 _ (levelRegion_member a saved)).2.2
  have layout : lexerS3.layout "Level" = .ok levelLayout := rfl
  have valid : levelLayout.valid = true := rfl
  have facts : ∀ buf i field b fld addr, levelLookup a saved buf i field = .ok (b,fld,addr) →
      buf = levelName saved ∧ i < 5793 ∧ b = levelBuffer a saved ∧
      levelLayout.fields.find? (·.name == field) = some fld ∧ addr = levelAddress a saved i fld.offset ∧ fld ∈ levelLayout.fields := by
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
      fld.offset+fld.ty.bytes ≤ 16 ∧
      (levelAddress a saved i fld.offset).toNat = (levelBase a saved).toNat+i*16+fld.offset := by
    intro i fld hi hf
    simp only [levelLayout,List.mem_cons,List.mem_nil_iff,or_false] at hf
    rcases hf with rfl | rfl <;>
      simp (disch := omega) [levelAddress,Ty.bytes,Width.bits,Nat.mod_eq_of_lt]
  have allowed : ∀ s buf i field b fld addr site,
      levelLookup a saved buf i field = .ok (b,fld,addr) →
      AccessAllowed lexerS3 a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
    intro s buf i field b fld addr site run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨fits,ha⟩ := bounds i fld hi hmem
    refine ⟨levelRegion a saved,levelRegion_member a saved,rfl,rfl,nowrap,?_,?_,rfl,?_,?_⟩
    · change (levelBase a saved).toNat ≤ (levelAddress a saved i fld.offset).toNat
      rw [ha]; omega
    · change (levelAddress a saved i fld.offset).toNat+fld.ty.bytes ≤ (levelBase a saved).toNat+5793*16
      rw [ha]; omega
    · cases saved <;> simp [levelRegion]
    · cases saved <;> simp [levelRegion]
  refine ⟨?_,allowed,?_⟩
  · intro s buf idx field i b fld addr heval run
    rcases facts _ _ _ _ _ _ run with ⟨rfl,hi,rfl,hfind,rfl,hmem⟩
    obtain ⟨fits,ha⟩ := bounds i fld hi hmem
    have arange : (levelBase a saved).toNat+i*16+fld.offset+fld.ty.bytes ≤ 2^64 := by omega
    cases hev : FragmentV1.eval c.frame s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      simp only [accessAddress,level_buffer h saved,levelBuffer,layout,valid,Bool.not_true,Bool.false_eq_true,↓reduceIte,
        hfind,Option.toExcept,hev,hn,Bind.bind,Except.bind,Pure.pure,Except.pure]
      cases saved <;>
        simp only [levelBase,Bool.false_eq_true,Bool.true_eq,↓reduceIte] at nowrap align arange <;>
        simp [levelLayout,hi,nowrap,align,arange,levelBuffer,levelRegion,levelBase,levelName,levelAddress,
          show (BufferRole.levels != BufferRole.source) = true from rfl,
          show (BufferRole.levels != BufferRole.constant) = true from rfl,
          show (BufferRole.saved != BufferRole.source) = true from rfl,
          show (BufferRole.saved != BufferRole.constant) = true from rfl]
  · intro s buf i field b fld addr v run typed
    exact store_immutable_of_allowed lexerS3 a s b fld addr v default
      h.1.1.2.2.2.2.2.2.2.1 (allowed s buf i field b fld addr default run) typed

#print axioms level_lookup_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
