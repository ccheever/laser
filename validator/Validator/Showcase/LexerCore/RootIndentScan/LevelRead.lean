import Validator.Showcase.LexerCore.RootIndentScan.LevelLookup
import Validator.Showcase.LexerCore.Rules.ReadExec

/-!
[inferred] Reads of the current stack's indentation fields are justified by
its initialized nine-byte prefixes and the actual scratch descriptor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no oracle assumption for indentation loads.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def indentFetch (a : EntryInput) (c : Config) (count : Nat) : Symbolic.Fetch := fun name i field =>
  if name = "levels" ∧ i < count ∧ field = "indent" then .ok (u64 (levelIndent c a.scratch i))
  else .error "outside initialized indentation prefix"

theorem level_indent_address (a : EntryInput) (i : Nat) :
    levelAddress (levelsRegion a) i .indent = a.scratch + BitVec.ofNat 64 (16*i) := by
  simp [levelAddress,levelsRegion,LevelField.field,Nat.mul_comm,BitVec.ofNat_add]

 theorem indent_fetch_sound (a : EntryInput) (c : Config) (count paid : Nat)
    (buffers : RootBuffers a c) (stack : IndentStack a c a.scratch count paid) :
    Symbolic.FetchSound lexerS3 a c.frame c.state.mem c.state.initialized (indentFetch a c count) := by
  intro s name idx field i value check mem initialized evaluated fetched
  unfold indentFetch at fetched
  split at fetched
  next inside =>
    rcases inside with ⟨rfl,index,rfl⟩
    cases fetched
    have safe := level_address_safe a c.frame s "levels" (levelsRegion a) .indent idx i false check.site
      (root_levels buffers) rfl (levels_region_properties buffers).1 (levels_region_properties buffers).2
      (levels_region_member a) rfl (by intro eq; cases eq) (by intro eq; cases eq)
      evaluated (by have := stack.2.1; omega) (by
        intro _ j bound
        rw [initialized,level_indent_address]
        exact initialized_level_field c a.scratch i count .indent stack.2.2.2.1 index j bound)
    refine ⟨_,_,_,safe.1,?_,safe.2⟩
    simp only [LevelField.field,Ty.read,level_indent_address,mem,u64,levelIndent]
    congr 1
    exact (BitVec.ofNat_toNat 64 _).symm
  next outside => contradiction

#print axioms indent_fetch_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
