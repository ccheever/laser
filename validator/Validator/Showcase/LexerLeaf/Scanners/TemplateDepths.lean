import Validator.Showcase.LexerLeaf.Scanners.TokenFrame

/-!
[inferred] A proof-side map records initialized frame depths; popped records may remain known.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized active frames and bounded depths.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

abbrev Depths := Nat → Option (BitVec 32)

def noDepths : Depths := fun _ => none

def setDepth (model : Depths) (index : Nat) (depth : BitVec 32) : Depths :=
  fun j => if j = index then some depth else model j

def FramesAgree (a : EntryInput) (scratch slots : Nat) (c : Config) (model : Depths) : Prop :=
  ∀ j depth, model j = some depth → j < slots ∧ Initialized c a.tokens (16*(scratch+j)) 16 ∧
    (readToken c.state.mem a.tokens (scratch+j)).start = depth

def DepthBound (model : Depths) (bound : Nat) : Prop :=
  ∀ j depth, model j = some depth → depth.toNat ≤ bound

def ActiveDepths (model : Depths) (frames : Nat) : Prop :=
  ∀ j, j < frames → ∃ depth, model j = some depth

theorem noDepths_agree (a : EntryInput) (scratch slots : Nat) (c : Config) : FramesAgree a scratch slots c noDepths := by
  intro j depth h; contradiction

theorem noDepths_bound (bound : Nat) : DepthBound noDepths bound := by intro j d h; contradiction

theorem DepthBound.mono (h : DepthBound model old) (bound : old ≤ next) : DepthBound model next := by
  intro j depth hm
  exact Nat.le_trans (h j depth hm) bound

theorem DepthBound.update (h : DepthBound model bound) (hd : depth.toNat ≤ bound) :
    DepthBound (setDepth model index depth) bound := by
  intro j value hm
  by_cases same : j = index
  · subst j
    have he : depth = value := by simpa [setDepth] using hm
    simpa only [← he] using hd
  · exact h j value (by simpa [setDepth,same] using hm)

theorem ActiveDepths.mono (h : ActiveDepths model frames) (bound : next ≤ frames) : ActiveDepths model next := by
  intro j hj
  exact h j (by omega)

theorem ActiveDepths.push (h : ActiveDepths model frames) : ActiveDepths (setDepth model frames depth) (frames+1) := by
  intro j hj
  by_cases same : j = frames
  · subst j; exact ⟨depth,by simp [setDepth]⟩
  · obtain ⟨v,hv⟩ := h j (by omega)
    exact ⟨v,by simp [setDepth,same,hv]⟩

theorem framesAgree_update (before : Config) (after : Config)
    (h : FramesAgree a scratch slots before model) (hj : j < slots)
    (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hcap : scratch+slots ≤ a.tokenCapacity)
    (byte : ByteEffect (TokenRange a (scratch+j) 1) before.state after.state)
    (initialized : Initialized after a.tokens (16*(scratch+j)) 16)
    (read : (readToken after.state.mem a.tokens (scratch+j)).start = depth) :
    FramesAgree a scratch slots after (setDepth model j depth) := by
  intro k value hm
  by_cases same : k = j
  · subst k
    have he : depth = value := by simpa [setDepth] using hm
    subst value
    exact ⟨hj,initialized,read⟩
  · have old : model k = some value := by simpa [setDepth,same] using hm
    obtain ⟨hk,hi,hr⟩ := h k value old
    refine ⟨hk,?_,?_⟩
    · intro off hoff
      exact byte.2.1 _ (hi off hoff)
    · rw [readToken_of_byteEffect hn (by omega) (by omega) (by omega) byte]
      exact hr

#print axioms framesAgree_update
end Validator.Showcase.FragmentV1.Lexer.Scanners
