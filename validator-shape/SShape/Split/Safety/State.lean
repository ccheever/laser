import SShape.Split.Safety.Local

/-!
[inferred] Ordinary bytes agree; initialized saved links carry a code-origin
relation. The live scalar relation excludes LR and is interpreted separately.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — state the actual source/target safety invariant.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Control (readByte BytesEqual LinkWords)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev EqualLive := SPromote.PureSound.EqualInputs

def ReturnOrigin (run : Run) (left right : Addr) : Prop :=
  (left = run.target.entry.machine.x 30 ∧ right = run.target.entry.machine.x 30) ∨
  ∃ call, call < 4419 ∧ (∃ off, Certificate.source call = .branch true off) ∧
    left = run.a.imageBase+BitVec.ofNat 64 (4*(call+1)) ∧
    right = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point (call+1))

structure Heap (run : Run) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (Reference.state run.a run.target).entry
  targetEntry : target.entry = run.target.entry
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  bytes : BytesEqual (readByte run.a) source target
  ghosts : ∀ address, source.initialized address = target.initialized address
  link : ReturnOrigin run (source.machine.x 30) (target.machine.x 30)
  words : LinkWords run.a.frames (ReturnOrigin run) source target

structure Related (run : Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop where
  heap : Heap run source target
  values : EqualLive (Local.live index) source.machine target.machine
  sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point index)

theorem initial_regions (run : Run) :
    (Reference.state run.a run.target).entry.regions = run.target.entry.regions := by
  rw [run.entry.canonical]
  rfl

theorem initial_ghosts (run : Run) :
    ∀ address, (Reference.state run.a run.target).initialized address = run.target.initialized address := by
  intro address
  change entryInitialized lexerS3 run.a address = run.target.initialized address
  exact congrFun run.machine.2.1.symm address

theorem read_not_link (run : Run) (address : Addr) (member : readByte run.a address) :
    STune.Split.Control.notLinkByte run.a.frames address := by
  obtain ⟨old,input,_state,_instructions⟩ := source_antecedent run
  have result := STune.Split.Control.read_not_link old
  rw [input] at result
  exact result address member

set_option maxHeartbeats 0 in
theorem pool_tail : STune.tunedImage.words.drop 6027 = shapedImage.words.drop 6027 := by decide +kernel

theorem pool_placed (base : Addr) (source target : Mem)
    (sourcePlaced : Placed STune.tunedImage.words base source)
    (targetPlaced : Placed shapedImage.words base target) :
    ∀ byte, byte < 312 → source (base+24108+BitVec.ofNat 64 byte) = target (base+24108+BitVec.ofNat 64 byte) := by
  intro byte bound
  have leftBound : 6027+byte/4 < STune.tunedImage.words.length := by rw [STune.DecodeFacts.word_count]; omega
  have rightBound : 6027+byte/4 < shapedImage.words.length := by rw [DecodeFacts.word_count]; omega
  have same := congrArg (fun words : List (BitVec 32) => words[byte/4]?) pool_tail
  simp only [List.getElem?_drop,List.getElem?_eq_getElem leftBound,List.getElem?_eq_getElem rightBound,Option.some.injEq] at same
  have left := SClean.Split.Control.placed_byte _ base source sourcePlaced _ leftBound (byte%4) (Nat.mod_lt _ (by decide))
  have right := SClean.Split.Control.placed_byte _ base target targetPlaced _ rightBound (byte%4) (Nat.mod_lt _ (by decide))
  have address : base+BitVec.ofNat 64 (4*(6027+byte/4))+BitVec.ofNat 64 (byte%4) = base+24108+BitVec.ofNat 64 byte := by
    have numeric : 4*(6027+byte/4)+byte%4 = 24108+byte := by omega
    rw [BitVec.add_assoc,←BitVec.ofNat_add,numeric,BitVec.ofNat_add,←BitVec.add_assoc]
    rfl
  rw [address,same] at left
  rw [address] at right
  exact left.trans right.symm

theorem initial_bytes (run : Run) : BytesEqual (readByte run.a) (Reference.state run.a run.target) run.target := by
  intro address member
  rcases member with data | ⟨byte,bound,rfl⟩
  · obtain ⟨region,found,inside⟩ := data.1
    exact Reference.preserve run.a run.memory run.target run.contract run.entry region found address inside
  · exact pool_placed run.a.imageBase _ _ (Reference.artifact run.a run.target run.entry).placed run.entry.placed byte bound

theorem initial_link_words (run : Run) : LinkWords run.a.frames (ReturnOrigin run) (Reference.state run.a run.target) run.target := by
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
  have link : run.target.machine.x 30 = run.target.entry.machine.x 30 := by
    rw [run.entry.canonical]
    rfl
  exact ⟨rfl,rfl,run.machine.2.2.2.2.2.2.2.2,run.machine.2.2.2.2.2.2.2.2,rfl,
    initial_bytes run,initial_ghosts run,Or.inl ⟨link,link⟩,initial_link_words run⟩

end SShape.Split.Safety
