import SShape.Split.Control.ReadDomain
import SShape.Split.Control.Data

/-! [inferred] Only data and the unchanged pool tail are byte-equal. Actual
return pointers instead retain their source and target code origins.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize the independent control simulation.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

set_option maxHeartbeats 0 in
theorem pool_tail : STune.tunedImage.words.drop 6027 = shapedImage.words.drop 6027 := by decide +kernel

theorem pool_word (index : Nat) (bound : index < 78) :
    STune.tunedImage.words[6027+index]'(by rw [STune.DecodeFacts.word_count]; omega) =
      shapedImage.words[6027+index]'(by rw [DecodeFacts.word_count]; omega) := by
  have same := congrArg (fun words : List (BitVec 32) => words[index]?) pool_tail
  simpa only [List.getElem?_drop,
    List.getElem?_eq_getElem (show 6027+index < STune.tunedImage.words.length by rw [STune.DecodeFacts.word_count]; omega),
    List.getElem?_eq_getElem (show 6027+index < shapedImage.words.length by rw [DecodeFacts.word_count]; omega),
    Option.some.injEq] using same

theorem pool_placed (base : Addr) (source target : Mem)
    (sourcePlaced : Placed STune.tunedImage.words base source)
    (targetPlaced : Placed shapedImage.words base target) :
    ∀ i, i < 312 → source (base+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) =
      target (base+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) := by
  intro i bound
  have byteBound : i%4 < 4 := Nat.mod_lt _ (by decide)
  have left := SClean.Split.Control.placed_byte STune.tunedImage.words base source sourcePlaced (6027+i/4)
    (by rw [STune.DecodeFacts.word_count]; omega) (i%4) byteBound
  have right := SClean.Split.Control.placed_byte shapedImage.words base target targetPlaced (6027+i/4)
    (by rw [DecodeFacts.word_count]; omega) (i%4) byteBound
  rw [pool_word (i/4) (by omega)] at left
  have address : base+BitVec.ofNat 64 (4*(6027+i/4))+BitVec.ofNat 64 (i%4) =
      base+BitVec.ofNat 64 24108+BitVec.ofNat 64 i := by
    have arithmetic : 4*(6027+i/4)+i%4 = 24108+i := by omega
    rw [BitVec.add_assoc,←BitVec.ofNat_add,arithmetic,BitVec.ofNat_add,←BitVec.add_assoc]
  rw [address] at left right
  exact left.trans right.symm


theorem initial_read_bytes (run : Run) :
    BytesEqual (readByte run.a) (Reference.state run.a run.target) run.target := by
  intro address member
  rcases member with data | ⟨byte,bound,rfl⟩
  · obtain ⟨region,found,inside⟩ := data.1
    exact Reference.preserve run.a run.memory run.target run.contract run.entry region found address inside
  · exact pool_placed run.a.imageBase _ _ (Reference.artifact run.a run.target run.entry).placed run.entry.placed byte bound

def host (run : Run) : Addr := run.target.entry.machine.x 30

def ReturnOrigin (run : Run) (left right : Addr) : Prop :=
  (left = host run ∧ right = host run) ∨ ∃ call, call < 4419 ∧
    (∃ off, Certificate.source call = .branch true off) ∧
    left = run.a.imageBase+BitVec.ofNat 64 (4*(call+1)) ∧
    right = run.a.imageBase+BitVec.ofNat 64 (4*point (call+1))

structure Heap (run : Run) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (Reference.state run.a run.target).entry
  targetEntry : target.entry = run.target.entry
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  bytes : BytesEqual (readByte run.a) source target
  link : ReturnOrigin run (source.machine.x 30) (target.machine.x 30)
  words : STune.Split.Control.LinkWords run.a.frames (ReturnOrigin run) source target

theorem initial_link_words (run : Run) (relation : Addr → Addr → Prop) :
    STune.Split.Control.LinkWords run.a.frames relation (Reference.state run.a run.target) run.target := by
  intro offset member initialized
  have bounds := SPromote.ProtectedMemory.link_bounds offset member
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
    have nowrap := run.entry.frameNoWrap
    change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
      (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
    rw [Lower.add_toNat _ offset (by omega)]
    omega
  have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
  change entryInitialized lexerS3 run.a _ = true at initialized
  rw [absent] at initialized
  contradiction

theorem initial_heap (run : Run) : Heap run (Reference.state run.a run.target) run.target := by
  have link : run.target.machine.x 30 = host run := by
    unfold host
    rw [run.entry.canonical]
    rfl
  exact ⟨rfl,rfl,run.machine.2.2.2.2.2.2.2.2,run.machine.2.2.2.2.2.2.2.2,rfl,
    initial_read_bytes run,Or.inl ⟨link,link⟩,initial_link_words run _⟩

end SShape.Split.Control
