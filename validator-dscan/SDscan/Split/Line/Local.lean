import SDscan.Split.Line.LoopSafe
import SDscan.Split.Line.ScalarLoop

/-! [inferred] A complete local encoded execution, with all conclusions
sharing one list, fuel and final state. This is not the whole-caller row.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — combine real execution, safety and fetch evidence without mixing paths.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem visit_ghost (offsets : List Nat) (state : FragmentV1Machine.State)
    (bound : ∀ offset ∈ offsets, offset < 16) :
    (Word.execute (offsets.map instruction) state).initialized = state.initialized := by
  induction offsets generalizing state with
  | nil => rfl
  | cons offset rest ih =>
    exact (ih (Word.exec (instruction offset) state) (fun i member => bound i (by simp [member]))).trans
      (gap_ghost offset (bound offset (by simp)) state)

theorem local_execution (a : EntryInput) (state : FragmentV1Machine.State) (start : Nat)
    (area : SourceArea a state) (inside : start ≤ a.n) (nBound : a.n < 2^64)
    (pointer : state.machine.x 1 = a.source)
    (cursor : state.machine.x 13 = BitVec.ofNat 64 start)
    (limit : state.machine.x 9 = BitVec.ofNat 64 a.n)
    (constant : state.machine.v 1 = Showcase.splat 10)
    (sentinel : ScanSpec.byteAt state.machine.mem a.source a.n = 10)
    (pc : state.machine.pc = state.entry.input.imageBase+17448)
    (placed : Placed (after 3).words state.entry.input.imageBase state.machine.mem)
    (aligned : state.entry.input.imageBase.toNat%4 = 0)
    (nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64) :
    ∃ result code final,
      ScanSpec.LeastBoundary (ScanSpec.lineKeep state.machine.mem a.source) start a.n result ∧
      code = loopCode ((result-start)/16) ∧
      Word.Decodes code state ∧ final = Word.execute code state ∧
      (after 3).machine.run code.length state = some final ∧
      Word.Safe code state ∧ Word.InCode (after 3).toArtifact code state ∧
      (∀ instruction ∈ code, ReservedInstruction instruction) ∧
      final.machine.x 13 = BitVec.ofNat 64 result ∧
      final.machine.pc = state.entry.input.imageBase+336 ∧
      final.machine.mem = state.machine.mem ∧ final.initialized = state.initialized ∧
      DataFrame state.machine final.machine := by
  obtain ⟨result,least,found⟩ := least_lf state.machine.mem a.source start a.n inside sentinel
  let blocks := (result-start)/16
  let code := loopCode blocks
  let final := Word.execute code state
  have before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt state.machine.mem a.source i ≠ 10 := by
    intro i lo hi
    exact bne_iff_ne.mp (least.2.2.1 i lo hi)
  have loopPC : state.machine.pc = (state.entry.input.imageBase+17440)+8 := by rw [pc]; bv_omega
  have follows := loop_follows blocks state.machine.mem a.source (state.entry.input.imageBase+17440) result
    found state.machine start least.1 rfl before rfl pointer cursor constant loopPC
  have decoded := loop_decodes blocks state placed follows
  have safe := loop_safe blocks a state.machine.mem result least.2.1 found state area start
    least.1 rfl before rfl pointer cursor constant
  have inCode := loop_inCode blocks state aligned nowrap follows
  have outcome := loop_result blocks state.machine.mem a.source a.n result nBound least.2.1 found
    state.machine start least.1 rfl before rfl pointer cursor limit constant
  have framed := loop_frame blocks state.machine
  refine ⟨result,code,final,least,rfl,decoded,rfl,Word.run_of_decodes code state decoded,safe,inCode,?_,?_,?_,?_,?_,?_⟩
  · intro instruction member
    exact line_reserved instruction (loop_member blocks instruction member)
  · rw [execute_calculate]; exact outcome.1
  · rw [execute_calculate,outcome.2,pc]; bv_omega
  · rw [execute_calculate]; exact framed.1
  · change (Word.execute (loopCode blocks) state).initialized = state.initialized
    rw [←loop_visit_code]
    exact visit_ghost _ state (loop_visits_bound blocks)
  · rw [execute_calculate]; exact framed

#print axioms local_execution
end SDscan.Split.Line
