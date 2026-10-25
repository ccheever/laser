import Validator.Showcase.LexerCore.RootIndentScan.LevelRead

/-!
[inferred] Popping reads the attribute flag of an initialized current top.
The Boolean is decoded by the frozen field type from the actual byte.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized attribute reads for dedent.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def levelAttribute (a : EntryInput) (c : Config) (i : Nat) : Bool :=
  c.state.mem (a.scratch+BitVec.ofNat 64 (16*i+8)) != 0

def attributeFetch (a : EntryInput) (c : Config) (count : Nat) : Symbolic.Fetch := fun name i field =>
  if name = "levels" ∧ i < count ∧ field = "attributes" then .ok (.bool (levelAttribute a c i))
  else .error "outside initialized attribute prefix"

theorem level_attribute_address (a : EntryInput) (i : Nat) :
    levelAddress (levelsRegion a) i .attributes = a.scratch+BitVec.ofNat 64 (16*i+8) := by
  simp [levelAddress,levelsRegion,LevelField.field,Nat.mul_comm,BitVec.ofNat_add,BitVec.add_assoc]

 theorem attribute_fetch_sound (a : EntryInput) (c : Config) (count paid : Nat)
    (buffers : RootBuffers a c) (stack : IndentStack a c a.scratch count paid) :
    Symbolic.FetchSound lexerS3 a c.frame c.state.mem c.state.initialized (attributeFetch a c count) := by
  intro state name idx field i value check mem initialized evaluated fetched
  unfold attributeFetch at fetched
  split at fetched
  next inside =>
    rcases inside with ⟨rfl,index,rfl⟩
    cases fetched
    have safe := level_address_safe a c.frame state "levels" (levelsRegion a) .attributes idx i false check.site
      (root_levels buffers) rfl (levels_region_properties buffers).1 (levels_region_properties buffers).2
      (levels_region_member a) rfl (by intro eq; cases eq) (by intro eq; cases eq)
      evaluated (by have := stack.2.1; omega) (by
        intro _ j bound
        rw [initialized,level_attribute_address]
        exact initialized_level_field c a.scratch i count .attributes stack.2.2.2.1 index j bound)
    refine ⟨_,_,_,safe.1,?_,safe.2⟩
    simp only [LevelField.field,Ty.read,level_attribute_address,mem,levelAttribute]
  next outside => contradiction

#print axioms attribute_fetch_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
