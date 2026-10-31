import SDscan.Split.Line.Prior.ByteAt.AtHomes
import Validator.Showcase.BodyProof

/-! [inferred] Instantiate the exact byte-at summary with the actual padded
source and frame separation. Accepted results now imply cursor bounds for a
real instruction list; connecting every preceding scan caller remains open.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive lookahead bounds from the pinned callee semantics.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem result_byte (s : Arm64.State) : (atResult s).setWidth 8 =
    Sentinel.guardedByte s.mem (atSource s) (atIndex s) (atCapacity s) := by
  unfold atResult Sentinel.guardedByte
  split <;> simp_all [BitVec.setWidth_setWidth_of_le _ (by decide : 8 ≤ 64),IdentStep.load_byte]

theorem actual_separate (run : Run 3) (s : Arm64.State) (base : s.x 6 = run.a.frames)
    (source : atSource s = run.a.source) (capacity : atCapacity s = BitVec.ofNat 64 (run.a.n+64))
    (inside : (atIndex s).toNat < (atCapacity s).toNat) :
    ∀ j, j < 8 → atSource s+atIndex s ≠ s.x 6+2808+BitVec.ofNat 64 j := by
  intro j small same
  have n : run.a.n+64 < 2^64 := by
    have bound := run.contract.1
    change run.a.n ≤ 16777214 at bound
    omega
  have bound : (atIndex s).toNat < run.a.n+64 := by
    rw [capacity,BitVec.toNat_ofNat,Nat.mod_eq_of_lt n] at inside
    exact inside
  have wrap := Contract.source_noWrap run.a run.memory run.contract
  change run.a.source.toNat+(run.a.n+64) ≤ 2^64 at wrap
  have sourceNum : (run.a.source+atIndex s).toNat = run.a.source.toNat+(atIndex s).toNat := by
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using
      Lower.add_toNat run.a.source (atIndex s).toNat (by omega)
  have frameEq : run.a.frames+2808+BitVec.ofNat 64 j = run.a.frames+BitVec.ofNat 64 (2808+j) := by
    rw [BitVec.ofNat_add,BitVec.add_assoc]; rfl
  have frameNum := Lower.add_toNat run.a.frames (2808+j) (by have fw := run.entry.frameNoWrap; change run.a.frames.toNat+25904 ≤ 2^64 at fw; omega)
  have separate := privateFrameRegion_disjoint run.contract (Contract.source_member run.a)
    (by change BufferRole.source ≠ .frames; decide)
  change run.a.frames.toNat+25904 ≤ run.a.source.toNat ∨
    run.a.source.toNat+(run.a.n+64) ≤ run.a.frames.toNat at separate
  rw [source,base,frameEq] at same
  have equal := congrArg BitVec.toNat same
  rw [sourceNum,frameNum] at equal
  omega

theorem actual_summary (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (source : atSource state.machine = run.a.source)
    (capacity : atCapacity state.machine = BitVec.ofNat 64 (run.a.n+64)) :
    (Word.execute (atPath (atInside state.machine)) state).machine.x 0 = atResult state.machine ∧
    (Word.execute (atPath (atInside state.machine)) state).machine.pc = state.machine.x 30 := by
  have summary := at_summary state.machine (by rw [history.facts.base]; exact run.entry.frameNoWrap)
    (actual_separate run state.machine history.facts.base source capacity)
  rw [Word.execute_machine]
  exact ⟨summary.1,summary.2.2⟩

theorem accepted_letter_bound (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (source : atSource state.machine = run.a.source)
    (capacity : atCapacity state.machine = BitVec.ofNat 64 (run.a.n+64))
    (accepted : Spec.letter (((Word.execute (atPath (atInside state.machine)) state).machine.x 0).setWidth 8) = true) :
    (atIndex state.machine).toNat < run.a.n := by
  rw [(actual_summary run trace remaining state history source capacity).1,result_byte,source,capacity] at accepted
  exact Sentinel.actual_letter_bound run trace remaining state history _ accepted

#print axioms actual_summary
#print axioms accepted_letter_bound
end SDscan.Split.Line.Prior.ByteAt
