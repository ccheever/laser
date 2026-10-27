import S6.TemplateEffects

/-!
[inferred] A single stronger relation records complete touched frames and exact
untouched bytes. It is shared by every push/pop/brace branch; it contains no
branch or exit history. TemplateFullLoop and TemplateLoopJoint prove preservation
through the complete IR/source loop.
-- @ref LLP 0002.003.001#8-the-s6-pilot — measure whether one effect relation can replace per-branch histories.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

/-- Known slots have all four fields and all sixteen initialized bits. Unknown
slots preserve their old bytes/bits. The complement of scratch is unchanged. -/
def FullFrames (a : EntryInput) (initial : State) (scratch slots : Nat) (s : State) (model : Depths) : Prop :=
  (∀ x, ¬ TokenRange a scratch slots x → s.mem x = initial.mem x ∧ s.initialized x = initial.initialized x) ∧
  (∀ j depth, model j = some depth → j < slots ∧
    (∀ off, off < 16 → s.initialized (a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off)) = true) ∧
    readToken s.mem a.tokens (scratch+j) = ⟨depth,0,0,0⟩) ∧
  (∀ j, j < slots → model j = none → ∀ off, off < 16 →
    s.mem (a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off)) = initial.mem (a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off)) ∧
    s.initialized (a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off)) =
      initial.initialized (a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off)))

theorem full_frames_initial : FullFrames a s scratch slots s noDepths :=
  ⟨fun _ _ => ⟨rfl,rfl⟩,(by intro j d h; cases h),fun _ _ _ _ _ => ⟨rfl,rfl⟩⟩

/-- One record-effect rule handles both a push (four writes) and a brace update
(one write, with readback establishing the other fields). Popping writes nothing. -/
theorem full_frames_update (old : FullFrames a initial scratch slots s model)
    (hn : a.tokens.toNat+a.tokenCapacity*16 ≤ 2^64) (hc : scratch+slots ≤ a.tokenCapacity)
    (hj : j < slots) (effect : ByteEffect (TokenRange a (scratch+j) 1) s t)
    (init : ∀ off, off < 16 → t.initialized (a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off)) = true)
    (read : readToken t.mem a.tokens (scratch+j) = ⟨depth,0,0,0⟩) :
    FullFrames a initial scratch slots t (setDepth model j depth) := by
  have hi : scratch+j < a.tokenCapacity := by omega
  refine ⟨?_,?_,?_⟩
  · intro x outside
    have localOutside : ¬ TokenRange a (scratch+j) 1 x :=
      fun inside => outside (tokenRange_subset (by omega) (by omega) x inside)
    exact ⟨(effect.1 x localOutside).1.trans (old.1 x outside).1,
      (effect.1 x localOutside).2.trans (old.1 x outside).2⟩
  · intro k value known
    by_cases same : k = j
    · subst k
      have he : depth = value := by simpa [setDepth] using known
      subst value
      exact ⟨hj,init,read⟩
    · have knownOld : model k = some value := by simpa [setDepth,same] using known
      obtain ⟨hk,initialized,readOld⟩ := old.2.1 k value knownOld
      refine ⟨hk,fun off hoff => effect.2.1 _ (initialized off hoff),?_⟩
      have preserved := readToken_of_byteEffect
        (before := {state := s,frame := ⟨"",[],[],[]⟩,todo := [],callers := []})
        (after := {state := t,frame := ⟨"",[],[],[]⟩,todo := [],callers := []})
        hn hi (by omega : scratch+k < a.tokenCapacity) (by omega : scratch+k ≠ scratch+j) effect
      exact preserved.trans readOld
  · intro k hk unknown off hoff
    have different : k ≠ j := by intro he; subst k; simp [setDepth] at unknown
    have unknownOld : model k = none := by simpa [setDepth,different] using unknown
    have outside := token_other_written hn hi (by omega : scratch+k < a.tokenCapacity)
      (by omega : scratch+k ≠ scratch+j) hoff
    have prior := old.2.2 k hk unknownOld off hoff
    exact ⟨(effect.1 _ outside).1.trans prior.1,(effect.1 _ outside).2.trans prior.2⟩

/-- The one relation is strong enough for the headline's complete heap equality,
including popped slots and old initialization in slots never touched. -/
theorem full_frames_unique (hs : FullFrames a initial scratch slots s model)
    (ht : FullFrames a initial scratch slots t model) : s.mem = t.mem ∧ s.initialized = t.initialized := by
  have atByte (x : Addr) : s.mem x = t.mem x ∧ s.initialized x = t.initialized x := by
    by_cases inside : TokenRange a scratch slots x
    · let delta := x.toNat-(a.tokens.toNat+16*scratch)
      let j := delta/16
      let off := delta%16
      have lower : a.tokens.toNat+16*scratch ≤ x.toNat := inside.1
      have upper : x.toNat < a.tokens.toNat+16*scratch+16*slots := inside.2
      have hj : j < slots := by dsimp [j,delta]; omega
      have ho : off < 16 := Nat.mod_lt _ (by decide)
      have hx : a.tokens.toNat+(16*(scratch+j)+off) = x.toNat := by
        dsimp [j,off,delta]
        omega
      have addr : x = a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off) := by
        calc
          x = BitVec.ofNat 64 (a.tokens.toNat+(16*(scratch+j)+off)) := by rw [hx]; simp
          _ = a.tokens+BitVec.ofNat 64 (16*(scratch+j)+off) := by simp [BitVec.ofNat_add]
      rw [addr]
      cases known : model j with
      | none =>
        have sOld := hs.2.2 j hj known off ho
        have tOld := ht.2.2 j hj known off ho
        exact ⟨sOld.1.trans tOld.1.symm,sOld.2.trans tOld.2.symm⟩
      | some depth =>
        have sKnown := hs.2.1 j depth known
        have tKnown := ht.2.1 j depth known
        exact ⟨token_bytes_ext s.mem t.mem a.tokens (scratch+j) off ho
          (sKnown.2.2.trans tKnown.2.2.symm),
          (sKnown.2.1 off ho).trans (tKnown.2.1 off ho).symm⟩
    · exact ⟨(hs.1 x inside).1.trans (ht.1 x inside).1.symm,
        (hs.1 x inside).2.trans (ht.1 x inside).2.symm⟩
  exact ⟨funext (fun x => (atByte x).1),funext (fun x => (atByte x).2)⟩

theorem full_frames_transport (h : FullFrames a initial scratch slots s model)
    (mem : t.mem = s.mem) (init : t.initialized = s.initialized) :
    FullFrames a initial scratch slots t model := by
  simpa only [FullFrames,mem,init] using h

#print axioms full_frames_update
#print axioms full_frames_unique
end S6.Pilot
