import SDscan.Split.Line.Frame
import SDscan.Split.Line.Boundary

/-! [inferred] The target path is proposed from the least LF distance.
Induction proves actual execution; the number of blocks is not an input
assumption on the caller.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify vector progress and the final clamp.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

local instance : BEq Arm64.Instr := ⟨fun a b => decide (a = b)⟩
local instance : LawfulBEq Arm64.Instr where
  eq_of_beq := of_decide_eq_true
  rfl := by intro a; exact decide_eq_true rfl

def loopCode : Nat → List Instr
  | 0 => hit
  | blocks+1 => miss ++ loopCode blocks

theorem miss_member : ∀ instruction ∈ miss, instruction ∈ gapCode.toList := by
  have checked : miss.all (fun i : Arm64.Instr => decide (i ∈ gapCode.toList)) = true := by decide +kernel
  intro i member
  exact of_decide_eq_true (List.all_eq_true.mp checked i member)

theorem hit_member : ∀ instruction ∈ hit, instruction ∈ gapCode.toList := by
  have checked : hit.all (fun i : Arm64.Instr => decide (i ∈ gapCode.toList)) = true := by decide +kernel
  intro i member
  exact of_decide_eq_true (List.all_eq_true.mp checked i member)

theorem loop_member (blocks : Nat) : ∀ instruction ∈ loopCode blocks, instruction ∈ gapCode.toList := by
  induction blocks with
  | zero => exact hit_member
  | succ blocks ih =>
    intro i member
    rcases List.mem_append.mp member with left | right
    · exact miss_member i left
    · exact ih i right

theorem loop_frame (blocks : Nat) (state : Arm64.State) :
    (calculate (loopCode blocks) state).mem = state.mem ∧
    (calculate (loopCode blocks) state).sp = state.sp ∧
    (∀ r : Fin 31, r.val ∉ [0,1,8,13] → (calculate (loopCode blocks) state).x r = state.x r) ∧
    (∀ r : Fin 32, r.val ∉ [0,1] → (calculate (loopCode blocks) state).v r = state.v r) :=
  code_frame _ (fun i member => gap_frame i (loop_member blocks i member)) state

theorem loop_result (blocks : Nat) (memory : Mem) (source : Addr) (limit result : Nat)
    (limitBound : limit < 2^64) (resultBound : result ≤ limit)
    (found : ScanSpec.byteAt memory source result = 10)
    (state : Arm64.State) (start : Nat)
    (inside : start ≤ result) (count : (result-start)/16 = blocks)
    (before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt memory source i ≠ 10)
    (bytes : state.mem = memory) (pointer : state.x 1 = source)
    (cursor : state.x 13 = BitVec.ofNat 64 start) (bound : state.x 9 = BitVec.ofNat 64 limit)
    (constant : state.v 1 = Showcase.splat 10) :
    (calculate (loopCode blocks) state).x 13 = BitVec.ofNat 64 result ∧
    (calculate (loopCode blocks) state).pc = state.pc-17112 := by
  induction blocks generalizing state start with
  | zero =>
    have small : result-start < 16 := by omega
    have least : ScanSpec.LeastBoundary (ScanSpec.lineKeep memory source) start limit result :=
      ⟨inside,resultBound,fun i lo hi => bne_iff_ne.mpr (before i lo hi),fun _ => by simp [ScanSpec.lineKeep,found]⟩
    have classified := block_distance memory source start limit result least found small
    have addressEq : address state = source+BitVec.ofNat 64 start := by rw [address,pointer,cursor]
    have nonzero : mask state.mem (address state) ≠ 0 := by rw [bytes,addressEq]; exact classified.1
    refine ⟨?_,hit_pc state constant nonzero⟩
    change (calculate hit state).x 13 = _
    rw [hit_cursor state constant nonzero]
    have delta : distance state = BitVec.ofNat 64 (result-start) := by
      apply BitVec.eq_of_toNat_eq
      rw [distance,bytes,addressEq,classified.2,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
    unfold destination
    rw [cursor,delta,←BitVec.ofNat_add,Nat.add_sub_of_le inside,bound]
    split
    · rfl
    · rename_i outside
      have limits : result = limit := by
        have r : (BitVec.ofNat 64 result).toNat = result := by rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
        have l : (BitVec.ofNat 64 limit).toNat = limit := by simp [Nat.mod_eq_of_lt limitBound]
        simp only [BitVec.lt_def,r,l] at outside
        omega
      rw [limits]
  | succ blocks ih =>
    have advance : start+16 ≤ result := by omega
    have addressEq : address state = source+BitVec.ofNat 64 start := by rw [address,pointer,cursor]
    have empty : mask state.mem (address state) = 0 := by
      rw [bytes,addressEq]
      apply (mask_zero _ _).mpr
      intro i hi
      have kept := before (start+i) (by omega) (by omega)
      simpa only [ScanSpec.byteAt,BitVec.ofNat_add,BitVec.add_assoc] using kept
    let next := calculate miss state
    have framed := code_frame miss (fun i member => gap_frame i (miss_member i member)) state
    have repeated := miss_constant state constant empty
    have nextCursor : next.x 13 = BitVec.ofNat 64 (start+16) := by
      dsimp [next]
      rw [miss_result state constant empty]
      simp +decide [gathered,Arm64.State.writeX,Arm64.State.writeV,cursor,BitVec.ofNat_add]
    have nextPC : next.pc = state.pc := by dsimp [next]; rw [miss_result state constant empty]
    have remaining : (result-(start+16))/16 = blocks := by omega
    have nextBound : next.x 9 = BitVec.ofNat 64 limit := (framed.2.2.1 9 (by decide)).trans bound
    have result := ih next (start+16) advance remaining (fun i lo hi => before i (by omega) hi)
      (framed.1.trans bytes) (repeated.2.trans pointer) nextCursor nextBound repeated.1
    simpa only [loopCode,calculate_append,←nextPC] using result

#print axioms loop_result
end SDscan.Split.Line
