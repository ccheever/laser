import SDscan.Split.InlineIdent.ScalarHelper.Step

/-! [inferred] Scalar scan iterations retain the descriptor, limit and source bytes.
-- @ref LLP 0002.003#34-producers — frame real scratch writes while advancing the local cursor.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure ScalarPathFacts (indices : List Nat) : Prop where
  bounds : ∀ index ∈ indices, (1832 ≤ index ∧ index < 1889) ∨ (1267 ≤ index ∧ index < 1282)
  localWrites : ∀ instruction ∈ indices.map scalarGet, scalarPrivateCheck instruction = true
  source : ∀ instruction ∈ indices.map scalarGet, scalarWordCheck 0x20e8 instruction = true
  length : ∀ instruction ∈ indices.map scalarGet, scalarWordCheck 0x20f0 instruction = true

theorem scalar_path_facts (indices : List Nat) (checked : scalarScanPathCheck indices = true) :
    ScalarPathFacts indices := by
  simp only [scalarScanPathCheck,Bool.and_eq_true] at checked
  obtain ⟨⟨⟨bounds,stores⟩,source⟩,length⟩ := checked
  exact ⟨fun index member => of_decide_eq_true (List.all_eq_true.mp bounds index member),
    List.all_eq_true.mp stores,List.all_eq_true.mp source,List.all_eq_true.mp length⟩

structure ScalarContext (a : EntryInput) (memory : Mem) (limit : Nat)
    (s : FragmentV1Machine.State) (cursor : Nat) : Prop where
  small : a.n+64 < 2^64
  limitN : limit ≤ a.n+1
  frameNoWrap : a.frames.toNat+25904 ≤ 2^64
  frame : s.machine.x 6 = a.frames
  position : s.machine.x 11 = BitVec.ofNat 64 cursor
  bound : s.machine.x 10 = BitVec.ofNat 64 limit
  source : s.machine.mem.readLE (s.machine.x 6+0x20e8) 8 = a.source
  length : s.machine.mem.readLE (s.machine.x 6+0x20f0) 8 = BitVec.ofNat 64 (a.n+64)
  bytes : ∀ offset, offset < a.n+64 →
    s.machine.mem (a.source+BitVec.ofNat 64 offset) = memory (a.source+BitVec.ofNat 64 offset)
  outside : ∀ offset, offset < a.n+64 → OutsidePrivate a.frames (a.source+BitVec.ofNat 64 offset)

theorem scalar_context_after (a : EntryInput) (memory : Mem) (limit cursor : Nat)
    (base : Addr) (s : FragmentV1Machine.State) (context : ScalarContext a memory limit s cursor)
    (step : ScalarStep base s true) :
    ScalarContext a memory limit (Word.execute (step.indices.map scalarGet) s) (cursor+1) := by
  have facts := scalar_path_facts step.indices step.checked
  have frame : (Word.execute (step.indices.map scalarGet) s).machine.x 6 = a.frames :=
    (step.gp 6 (by decide +kernel)).trans context.frame
  have bound : (Word.execute (step.indices.map scalarGet) s).machine.x 10 = BitVec.ofNat 64 limit :=
    (step.gp 10 (by decide +kernel)).trans context.bound
  have sourceWord : (Word.execute (step.indices.map scalarGet) s).machine.mem.readLE (a.frames+0x20e8) 8 =
      s.machine.mem.readLE (a.frames+0x20e8) 8 := by
    rw [Word.execute_machine]
    exact scalar_word_frame 0x20e8 _ s.machine facts.source a.frames context.frame context.frameNoWrap
  have lengthWord : (Word.execute (step.indices.map scalarGet) s).machine.mem.readLE (a.frames+0x20f0) 8 =
      s.machine.mem.readLE (a.frames+0x20f0) 8 := by
    rw [Word.execute_machine]
    exact scalar_word_frame 0x20f0 _ s.machine facts.length a.frames context.frame context.frameNoWrap
  refine ⟨context.small,context.limitN,context.frameNoWrap,frame,?_,bound,?_,?_,?_,context.outside⟩
  · have cursorEq := step.cursor
    change (Word.execute (step.indices.map scalarGet) s).machine.x 11 = s.machine.x 11+1 at cursorEq
    rw [context.position] at cursorEq
    rw [cursorEq]
    bv_omega
  · rw [frame,sourceWord,←context.frame]
    exact context.source
  · rw [frame,lengthWord,←context.frame]
    exact context.length
  · intro offset small
    rw [Word.execute_machine]
    exact (scalar_private_memory _ s.machine facts.localWrites a.frames context.frame context.frameNoWrap
      _ (context.outside offset small)).trans (context.bytes offset small)

#print axioms scalar_context_after
end SDscan.Split.InlineIdent.ScalarHelper
