import SClean.InitialGhost
import SClean.PoolIdentity
import Validator.S3.Source

/-!
[inferred] Reuse the frozen source's proved concrete root entry. Its scalar
cells and six ordinary buffers are unchanged; the single constant descriptor
moves to the cleaned image's actual canonical pool placement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport genuine entryStart results, not a hypothetical root relation.
-/
namespace SClean.PoolEntry
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def move (a : EntryInput) : Addr → Addr := fun _ => a.imageBase+BitVec.ofNat 64 24108

theorem buffers (a : EntryInput) (base : Nat) (target : FragmentV1Machine.State)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    (entryBuffers lexerS3 (ReferenceEntry.input a base)).map (PoolExpressions.buffer (move a)) = entryBuffers lexerS3 a := by
  have targetPools := PoolGeometry.clean_pools a target entry
  simp only [entryBuffers,ReferenceContract.pool_list,targetPools,List.map_append,List.map_cons,List.map_nil]
  rfl

theorem config (a : EntryInput) (base : Nat) (sourceMemory targetMemory : Mem) (target : FragmentV1Machine.State)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    PoolConfig.config (move a) targetMemory (entryInitialized lexerS3 a) []
      (Lexer.RootSplit.Init.config (ReferenceEntry.input a base) sourceMemory) =
      Lexer.RootSplit.Init.config a targetMemory := by
  unfold Lexer.RootSplit.Init.config Lexer.RootSplit.Init.frame PoolConfig.config PoolExpressions.frame
  have moved := buffers a base target entry
  rw [moved]
  rfl

theorem started (a : EntryInput) (base : Nat) (sourceMemory targetMemory : Mem) (target : FragmentV1Machine.State)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) (source : Config)
    (started : entryStart lexerS3 (ReferenceEntry.input a base) sourceMemory = .ok source) :
    entryStart lexerS3 a targetMemory = .ok
      (PoolConfig.config (move a) targetMemory (entryInitialized lexerS3 a) [] source) := by
  have same := Except.ok.inj ((Validator.S3.entry_start (ReferenceEntry.input a base) sourceMemory).symm.trans started)
  rw [←same,config a base sourceMemory targetMemory target entry]
  exact Validator.S3.entry_start a targetMemory

#print axioms buffers
#print axioms started
end SClean.PoolEntry
