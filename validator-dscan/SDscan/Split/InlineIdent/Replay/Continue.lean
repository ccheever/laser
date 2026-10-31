import SDscan.Split.InlineIdent.Replay.Incoming
import SDscan.Split.InlineIdent.Replay.Map.Facts

/-! [inferred] Rejoin the actual original execution after a local inline scan.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the continuation's context comes from its actual remaining source prefix.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def OriginReplayBoundary (old : SShape.Run) (replay : Nat) (s : FragmentV1Machine.State) : Prop :=
  ∃ number facts, number < 4938 ∧ originState number = some facts ∧ facts.Holds old.a (old.target.machine.x 30) s ∧
    originReplay number = some replay ∧ s.machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(originRow number).index) ∧
    ∀ call ∈ (originRow number).context, call < 4359

theorem origin_prefix_index (old : SShape.Run) (number : Nat) (bound : number < 4938)
    (facts : OriginState) (atNode : originState number = some facts)
    (s : FragmentV1Machine.State) (position : s.machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(originRow number).index))
    (index : Nat) (indexBound : index < 4359) (pc : s.machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*index)) :
    (originRow number).index = index := by
  have node := origin_node_facts number bound facts atNode
  have encoded : BitVec.ofNat 64 (4*(originRow number).index) = (BitVec.ofNat 64 (4*index) : Addr) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*(originRow number).index < 2^64 by have := node.indexBound; omega),
    Nat.mod_eq_of_lt (show 4*index < 2^64 by omega)] at numeric
  omega

theorem shaped_suffix_nonempty (old : SShape.Run) (head tail : List Instr) (split : old.shaped = head++tail)
    (index : Nat) (bound : index < 4359)
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*index)) : tail ≠ [] := by
  intro empty
  rw [empty,List.append_nil] at split
  have returned := (SShape.Split.Control.proof old).2
  change (Word.execute old.shaped old.target).machine.pc = old.target.entry.machine.x 30 at returned
  rw [split] at returned
  have snapshot : old.target.entry.machine.x 30 = old.target.machine.x 30 := by rw [old.entry.canonical]; rfl
  exact origin_shaped_outside old index bound (pc.symm.trans (returned.trans snapshot))

theorem inline_pair_continuation (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail) (target : FragmentV1Machine.State) (start limit : Nat)
    (pair : InlinePair old.a old.a.imageBase (Word.execute head old.target) target start limit (instruction::tail)) :
    OriginReplayBoundary old 1989 (Word.execute (pair.sourcePath.indices.map scalarGet) (Word.execute head old.target)) := by
  let prefixCode := head++pair.sourcePath.indices.map scalarGet
  have sourceSplit : old.shaped = prefixCode++pair.tail := by
    exact split.trans ((congrArg (fun remaining => head++remaining) pair.sourceSplit).trans (List.append_assoc .. |>.symm))
  have pc : (Word.execute prefixCode old.target).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*3446) := by
    rw [Word.execute_append]
    exact pair.sourcePath.pc
  have nonempty := shaped_suffix_nonempty old prefixCode pair.tail sourceSplit 3446 (by decide) pc
  cases suffix : pair.tail with
  | nil => exact False.elim (nonempty suffix)
  | cons next rest =>
    rw [suffix] at sourceSplit
    obtain ⟨number,facts,bound,atNode,holds,position,contextBound⟩ := origin_actual_prefix old prefixCode rest next sourceSplit
    have index := origin_prefix_index old number bound facts atNode _ position 3446 (by decide) pc
    have unique := (origin_macro_unique number bound).2.2.2 index
    have mapped : originReplay number = some 1989 := by rw [unique]; decide +kernel
    have result : OriginReplayBoundary old 1989 (Word.execute prefixCode old.target) :=
      ⟨number,facts,bound,atNode,holds,mapped,position,contextBound⟩
    simpa only [prefixCode,Word.execute_append] using result

#print axioms inline_pair_continuation
end SDscan.Split.InlineIdent
