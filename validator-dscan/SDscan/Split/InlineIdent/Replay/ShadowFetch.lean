import SDscan.Split.InlineIdent.Replay.ShadowFrame
import SDscan.Split.InlineIdent.Replay.Fetch

/-! [inferred] The scalar source-image shadow is actually fetched even without a local data-safety claim.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — bounded private stores preserve all placed image bytes at every prefix.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem shadow_image_outside (old : SShape.Run) (index byte : Nat) (bound : index < 6105) (byteBound : byte < 4) :
    OutsidePrivate old.a.frames (old.a.imageBase+BitVec.ofNat 64 (4*index)+BitVec.ofNat 64 byte) := by
  have separate := privateFrameRegion_disjoint old.contract (SPromote.ShiftedRegions.image_mem lexerS3 old.a)
    (by change BufferRole.constant ≠ .frames; decide)
  have extent : old.a.imageBytes = 24420 := by rw [old.entry.extent,SShape.DecodeFacts.word_count]
  have nowrap : old.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact old.entry.noWrap
  have numeric := Lower.add_toNat old.a.imageBase (4*index+byte) (by omega)
  intro inside
  rw [BitVec.add_assoc,←BitVec.ofNat_add,numeric] at inside
  change old.a.frames.toNat+25904 ≤ old.a.imageBase.toNat ∨ old.a.imageBase.toNat+old.a.imageBytes ≤ old.a.frames.toNat at separate
  rw [extent] at separate
  rcases separate with first | second <;> omega

theorem shadow_runtime_private_after (old : SShape.Run) (s : FragmentV1Machine.State) (instruction : Instr)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 1) s)
    (entryBase : s.entry.input.imageBase = old.a.imageBase) (base : s.machine.x 6 = old.a.frames)
    (checked : scalarPrivateCheck instruction = true) :
    SClean.ExecutablePath.Runtime lexerS3 (before 1) (Word.exec instruction s) := by
  refine ⟨?_,runtime.compatible,runtime.regions,runtime.aligned,runtime.nowrap,runtime.extent⟩
  have frame := scalar_private_frame [instruction] s (by intro other member; exact List.mem_singleton.mp member ▸ checked)
    old.a.frames base old.entry.frameNoWrap
  apply Word.placed_of_memory_frame (before 1).words s.entry.input.imageBase s.machine.mem (Word.exec instruction s).machine.mem runtime.placed
  intro index bound byte byteBound
  have count : (before 1).words.length = 6105 := word_count 1
  rw [count] at bound
  rw [entryBase]
  exact (frame _ (shadow_image_outside old index byte bound byteBound)).1

theorem shadow_before_decode (index : Nat) (bound : index < 4359) (unchanged : changedAt 0 index = false) :
    Arm64.decode ((before 1).words[index]!) = some (scalarGet index) := by
  have chunkBound : index/64 < 96 := by omega
  have offsetBound : index%64 < 64 := by omega
  have arithmetic : 64*(index/64)+index%64 = index := by omega
  have same := WordTransport.unchanged 0 ⟨index/64,chunkBound⟩ ⟨index%64,offsetBound⟩ (by simpa only [arithmetic] using unchanged)
  change WordTransport.wordAt 0 (64*(index/64)+index%64) = WordTransport.wordAt 1 (64*(index/64)+index%64) at same
  rw [arithmetic] at same
  have words : (before 1).words[index]! = (imageAt 0).words[index]! :=
    (replay_image_word 1 index (by omega)).trans (same.symm.trans (replay_image_word 0 index (by omega)).symm)
  rw [words]
  exact replay_original_decode index bound

theorem shadow_code_pc (base pc : Addr)
    (inside : CodePC (after 1).words (after 1).codeBitmap base pc) :
    CodePC (before 1).words (before 1).codeBitmap base pc := by
  have bitmap : (before 1).codeBitmap = (after 1).codeBitmap := by rfl
  simpa only [CodePC,InsideImage,show (before 1).words.length = 6105 from word_count 1,inline_word_count,bitmap] using inside

theorem shadow_fetched (old : SShape.Run) (indices : List Nat) (s : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 1) s)
    (entryBase : s.entry.input.imageBase = old.a.imageBase) (base : s.machine.x 6 = old.a.frames)
    (bounds : ∀ index ∈ indices, index < 4359 ∧ changedAt 0 index = false)
    (checked : ∀ instruction ∈ indices.map scalarGet, scalarPrivateCheck instruction = true)
    (follows : Follows scalarGet old.a.imageBase indices s.machine) :
    Word.Decodes (indices.map scalarGet) s ∧ Word.InCode (before 1).toArtifact (indices.map scalarGet) s := by
  induction indices generalizing s with
  | nil => exact ⟨trivial,trivial⟩
  | cons index rest ih =>
    have atIndex := bounds index (List.mem_cons_self ..)
    have current := checked (scalarGet index) (List.mem_cons_self ..)
    have wordBound : index < (before 1).words.length := by rw [show (before 1).words.length = 6105 from word_count 1]; omega
    have decoded : Arm64.decode (s.machine.mem.readLE s.machine.pc 4) = some (scalarGet index) := by
      rw [follows.1,←entryBase,runtime.placed index wordBound,←getElem!_pos (before 1).words index wordBound]
      exact shadow_before_decode index atIndex.1 atIndex.2
    have nextRuntime := shadow_runtime_private_after old s (scalarGet index) runtime entryBase base current
    have gpCheck := (Bool.and_eq_true_iff.mp current).2
    have nextBase : (Word.exec (scalarGet index) s).machine.x 6 = old.a.frames :=
      (scalar_frame_step _ _ gpCheck s.machine 6 (by decide +kernel)).trans base
    have tail := ih (Word.exec (scalarGet index) s) nextRuntime entryBase nextBase
      (fun i member => bounds i (List.mem_cons_of_mem index member))
      (fun instruction member => checked instruction (List.mem_cons_of_mem _ member)) follows.2
    refine ⟨⟨decoded,tail.1⟩,?_,tail.2⟩
    rw [follows.1,←entryBase]
    apply shadow_code_pc
    exact target_codePC s.entry.input.imageBase runtime.aligned (by
      have nowrap := runtime.nowrap
      rw [show (before 1).words.length = 6105 from word_count 1] at nowrap
      exact nowrap) index atIndex.1

theorem scalar_shadow_fetched (old : SShape.Run) (s : FragmentV1Machine.State) (finish : Nat)
    (path : ScalarLoopWitness old.a.imageBase s finish)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 1) s)
    (entryBase : s.entry.input.imageBase = old.a.imageBase) (base : s.machine.x 6 = old.a.frames) :
    Word.Decodes (path.indices.map scalarGet) s ∧ Word.InCode (before 1).toArtifact (path.indices.map scalarGet) s := by
  have checks := path.checked
  simp only [scalarScanPathCheck,Bool.and_eq_true] at checks
  apply shadow_fetched old path.indices s runtime entryBase base _ (List.all_eq_true.mp checks.1.1.2) path.follows
  intro index member
  have ranges := of_decide_eq_true (List.all_eq_true.mp checks.1.1.1 index member)
  refine ⟨by rcases ranges with first | second <;> omega,?_⟩
  change decide (1832 ≤ index ∧ index < 1875) = false
  rw [decide_eq_false_iff_not]
  rcases ranges with first | second <;> omega

#print axioms scalar_shadow_fetched
end SDscan.Split.InlineIdent
