import SDscan.Split.InlineIdent.Replay.Helper.JoinHomes
import SDscan.Split.InlineIdent.Replay.ScalarStores

/-! [inferred] The complete inline substitution preserves the demanded memory relation.
-- @ref LLP 0002.003#34-producers — prove byte frames for exact dirty homes and both initialized ghosts.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_helper_home_outside_dirty (base : Addr) (nowrap : base.toNat+25904 ≤ 2^64)
    (offset : Nat) (member : offset ∈ replayData.homes) (clean : offset ∉ replayData.helperHomes)
    (byte : Nat) (bound : byte < 8) :
    SPromote.PrivateMemory.Outside base replayData.helperHomes (base+BitVec.ofNat 64 (offset+byte)) := by
  intro dirty dirtyMember k kBound
  have left := replay_homes_valid offset member
  have right := replay_homes_valid dirty (replay_helper_homes_subset dirty dirtyMember)
  have different : offset ≠ dirty := by intro equal; exact clean (equal ▸ dirtyMember)
  have disjoint := relative_word_disjoint base offset dirty nowrap left.1 right.1 left.2.1 right.2.1 different byte bound k kBound
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using disjoint

theorem replay_helper_memory (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 1832) (member : next ∈ (replayRow number).next)
    (a : EntryInput) (base : Addr) (source target : FragmentV1Machine.State)
    (start limit finish : Nat) (scalar : ScalarHelper.ScalarLoopWitness base source finish)
    (neon : Helper.ScanWitness a base target start limit)
    (incoming : ReplayMemory a (replayRow number).live source target)
    (sourceBase : source.machine.x 6 = a.frames) (nowrap : a.frames.toNat+25904 ≤ 2^64) :
    ReplayMemory a (replayRow next).live (Word.execute (scalar.indices.map ScalarHelper.scalarGet) source)
      (Word.execute (neon.indices.map Helper.atTarget) target) := by
  have checks := scalar.checked
  simp only [ScalarHelper.scalarScanPathCheck,Bool.and_eq_true] at checks
  have scalarFrame := replay_private_path_frame replayData.helperHomes (scalar.indices.map ScalarHelper.scalarGet)
    source a.frames sourceBase (replay_helper_scalar_stores scalar.indices scalar.checked)
    (List.all_eq_true.mp checks.1.1.2)
  have targetFrame := Helper.path_memory neon.indices target neon.bounds
  apply replay_memory_framed a (replayRow number).live (replayRow next).live source target _ _ incoming
  · intro address retained
    apply scalarFrame address
    intro offset offsetMember byte byteBound
    exact retained.2 offset (replay_helper_homes_subset offset offsetMember) byte byteBound
  · intro address _
    exact targetFrame address
  · intro offset _ needed
    exact replay_helper_home_carry number next bound site member offset needed
  · intro offset homeMember needed byte byteBound
    exact scalarFrame _ (replay_helper_home_outside_dirty a.frames nowrap offset homeMember
      (replay_helper_home_dead number next bound site member offset needed) byte byteBound)
  · intro offset _ _ byte _
    exact targetFrame _

#print axioms replay_helper_memory
end SDscan.Split.InlineIdent
