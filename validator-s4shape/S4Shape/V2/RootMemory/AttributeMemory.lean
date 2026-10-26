import S4Shape.V2.RootMemory.BodyAssembly
import Validator.Showcase.LexerCore.RootStructural.Step

-- @ref LLP 0002.003#118-s4-the-route — instantiate the attribute store interpreter on the actual literal descriptor and shared region geometry.
namespace S4Shape.V2.RootMemory.AttributeMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c d : Config}

theorem variant_lookup_sound (h : RootBuffers a c)
    (buffer : d.frame.buffer "levels" = .ok (levelBuffer a)) : StoreLookupSound shapeProgram a d.frame (attrLookup a) := by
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
      AccessAllowed shapeProgram a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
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
    cases hev : Showcase.FragmentV1.eval d.frame s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      have layout : shapeProgram.layout "Level" = .ok levelLayout := rfl
      simp only [accessAddress,buffer,levelBuffer,layout,show levelLayout.valid = true from rfl,
        Bool.not_true,Bool.false_eq_true,↓reduceIte,
        show levelLayout.fields.find? (·.name == "attributes") = some attrField from rfl,
        Option.toExcept,hev,hn,Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp (disch := omega) [levelBuffer,levelLayout,attrField,hi,nowrap,align,levelAddress,Ty.bytes,
        show (BufferRole.levels != BufferRole.source) = true from rfl,
        show (BufferRole.levels != BufferRole.constant) = true from rfl]
      omega
  · intro s buf i field b fld addr v run typed
    exact store_immutable_of_allowed shapeProgram a s b fld addr v default
      h.1.1.2.2.2.2.2.2.2.1 (allowed s buf i field b fld addr default run) typed

#print axioms variant_lookup_sound
end S4Shape.V2.RootMemory.AttributeMemory
