import Validator.Showcase.LexerCore.RootIndentScan.LevelAccess
import Validator.Showcase.FragmentV1Rules.Stores

/-!
[inferred] Instantiate the generic store rules for the live indentation stack.
The lookup accepts only its two real fields, within the frozen 5,793 slots.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual scratch stores preserve immutable regions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic

def levelsRegion (a : EntryInput) : Region := ⟨"levels",.levels,a.scratch,5793*16,8,true⟩

 theorem levels_region_member (a : EntryInput) : levelsRegion a ∈ entryRegions lexerS3 a := by
  exact List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ List.mem_cons_self))

 theorem levels_region_properties (h : RootBuffers a c) :
    (levelsRegion a).NoWrap ∧ a.scratch.toNat % 8 = 0 := by
  have properties := h.1.1.2.2.2.2.2.2.1 _ (levels_region_member a)
  exact ⟨properties.1,properties.2.2⟩

 def levelsLookup (a : EntryInput) : Hoare.StoreLookup := fun name i field =>
  if name = "levels" ∧ i < 5793 then
    if field = "indent" then .ok (⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩,
      LevelField.indent.field,levelAddress (levelsRegion a) i .indent)
    else if field = "attributes" then .ok (⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩,
      LevelField.attributes.field,levelAddress (levelsRegion a) i .attributes)
    else .error "unknown Level field"
  else .error "outside live Level partition"

 theorem levels_lookup_safe (a : EntryInput) (c : Config) (h : RootBuffers a c)
    (s : State) (name : Name) (i : Nat) (field : Name) (b : Buffer) (fld : Field) (addr : Addr)
    (lookup : levelsLookup a name i field = .ok (b,fld,addr)) :
    ∀ site, AccessAllowed lexerS3 a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ := by
  unfold levelsLookup at lookup
  split at lookup
  next inside =>
    rcases inside with ⟨rfl,index⟩
    split at lookup
    next eq =>
      subst field
      cases lookup
      intro site
      have safe := level_address_safe a c.frame s "levels" (levelsRegion a) .indent
        (.lit (u64 i)) i true site (root_levels h) rfl (levels_region_properties h).1
        (levels_region_properties h).2 (levels_region_member a) rfl (by intro eq; cases eq) (by intro eq; cases eq)
        (by simp [eval,u64,Value.asNat,Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt (show i < 2^64 from by omega)])
        index (by intro impossible; contradiction)
      exact safe.2
    next eq =>
      split at lookup
      next eq =>
        subst field
        cases lookup
        intro site
        have safe := level_address_safe a c.frame s "levels" (levelsRegion a) .attributes
          (.lit (u64 i)) i true site (root_levels h) rfl (levels_region_properties h).1
          (levels_region_properties h).2 (levels_region_member a) rfl (by intro eq; cases eq) (by intro eq; cases eq)
          (by simp [eval,u64,Value.asNat,Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,Nat.mod_eq_of_lt (show i < 2^64 from by omega)])
          index (by intro impossible; contradiction)
        exact safe.2
      next eq => contradiction
  next outside => contradiction

 theorem levels_lookup_sound (a : EntryInput) (c : Config) (h : RootBuffers a c) :
    Hoare.StoreLookupSound lexerS3 a c.frame (levelsLookup a) := by
  constructor
  · intro s name idx field i b fld addr evaluated lookup
    unfold levelsLookup at lookup
    split at lookup
    next inside =>
      rcases inside with ⟨rfl,index⟩
      split at lookup
      next eq =>
        subst field
        cases lookup
        exact (level_address_safe a c.frame s "levels" (levelsRegion a) .indent idx i true
          ⟨"",0,0,[]⟩ (root_levels h) rfl (levels_region_properties h).1
          (levels_region_properties h).2 (levels_region_member a) rfl (by intro eq; cases eq) (by intro eq; cases eq)
          evaluated index (by intro impossible; contradiction)).1
      next eq =>
        split at lookup
        next eq =>
          subst field
          cases lookup
          exact (level_address_safe a c.frame s "levels" (levelsRegion a) .attributes idx i true
            ⟨"",0,0,[]⟩ (root_levels h) rfl (levels_region_properties h).1
            (levels_region_properties h).2 (levels_region_member a) rfl (by intro eq; cases eq) (by intro eq; cases eq)
            evaluated index (by intro impossible; contradiction)).1
        next eq => contradiction
    next outside => contradiction
  · intro s name i field b fld addr site lookup
    exact levels_lookup_safe a c h s name i field b fld addr lookup site
  · intro s name i field b fld addr value lookup typed
    exact Hoare.store_immutable_of_allowed lexerS3 a s b fld addr value ⟨"",0,0,[]⟩
      h.1.1.2.2.2.2.2.2.2.1
      (levels_lookup_safe a c h s name i field b fld addr lookup _) typed

#print axioms levels_lookup_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
