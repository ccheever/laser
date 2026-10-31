import SDscan.Split.Line.Prior.ReturnChecks

-- @ref LLP 0002.003#34-producers — interpret checked LR bit sets as real host and call continuations.
namespace SDscan.Split.Line.Prior.Returns
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Known (run : Run 3) (mask : Nat) (value : Addr) : Prop :=
  (mask.testBit 0 = true ∧ value = run.target.entry.machine.x 30) ∨
  ∃ call ∈ demandData.calls, mask.testBit (1+demandData.calls.idxOf call) = true ∧
    value = run.a.imageBase+BitVec.ofNat 64 (4*(call+1))

theorem Known.nonzero {run mask value} (known : Known run mask value) : mask ≠ 0 := by
  intro zero
  rcases known with ⟨bit,_⟩ | ⟨_,_,bit,_⟩ <;> simp [zero] at bit

theorem known_subset (run : Run 3) (left right : Nat) (value : Addr)
    (known : Known run left value) (subset : left &&& right = left) : Known run right value := by
  have bit (i : Nat) (yes : left.testBit i = true) : right.testBit i = true := by
    have both := congrArg (fun mask => mask.testBit i) subset
    simp only [Nat.testBit_and,yes,Bool.true_and] at both
    exact both
  rcases known with ⟨yes,equal⟩ | ⟨call,member,yes,equal⟩
  · exact Or.inl ⟨bit 0 yes,equal⟩
  · exact Or.inr ⟨call,member,bit _ yes,equal⟩

theorem known_call (run : Run 3) (index : Nat) (member : index ∈ demandData.calls) :
    Known run (callBit index) (run.a.imageBase+BitVec.ofNat 64 (4*(index+1))) := by
  refine Or.inr ⟨index,member,?_,rfl⟩
  simp +decide [callBit,Nat.testBit_shiftLeft]

theorem known_host (run : Run 3) : Known run 1 (run.target.entry.machine.x 30) :=
  Or.inl ⟨by decide +kernel,rfl⟩

def Words (run : Run 3) (state : FragmentV1Machine.State) : Prop :=
  ∀ offset ∈ SPromote.Context.links, state.initialized (run.a.frames+BitVec.ofNat 64 offset) = true →
    Known run (home offset) (state.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8)
structure At (run : Run 3) (i : Nat) (state : FragmentV1Machine.State) : Prop where
  register : Known run (row i) (state.machine.x 30)
  words : Words run state

theorem initial (run : Run 3) : At run 0 (Reference.state 3 run.a run.target) := by
  refine ⟨?_,?_⟩
  · rw [initial_pin]
    have canonical : (Reference.state 3 run.a run.target).machine.x 30 = run.target.entry.machine.x 30 := by
      rw [run.entry.canonical]; rfl
    rw [canonical]
    exact known_host run
  · intro offset member initialized
    have bounds := SPromote.ProtectedMemory.link_bounds offset member
    have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
      have nowrap := run.entry.frameNoWrap
      change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
      change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
        (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
      rw [Lower.add_toNat run.a.frames offset (by omega)]
      omega
    have absent := SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract _ inside
    change entryInitialized lexerS3 run.a _ = true at initialized
    rw [absent] at initialized
    contradiction

theorem words_frame (run : Run 3) (instruction : Instr) (source : FragmentV1Machine.State)
    (words : Words run source) (outside : LinkOutside run instruction source.machine) : Words run (Word.exec instruction source) := by
  intro offset member initialized
  have framed := STune.Split.Control.link_slot_frame run.a.frames source instruction outside
  have first := (framed offset member 0 (by decide)).1
  have firstGhost := (framed offset member 0 (by decide)).2
  simp only [BitVec.add_zero] at first firstGhost
  have before := words offset member (firstGhost.symm.trans initialized)
  have memory : (Word.exec instruction source).machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
    apply read_equal
    intro byte small
    exact (framed offset member byte small).1
  rw [memory]
  exact before

#print axioms known_subset
end SDscan.Split.Line.Prior.Returns
