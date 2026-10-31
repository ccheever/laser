import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Steps

/-! [inferred] Terminating real NEON loop under its explicit incoming context.
This local theorem does not assert that arbitrary Run prefixes have that context.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish the local loop from the whole row.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure LoopWitness (a : EntryInput) (base : Addr) (initial : FragmentV1Machine.State)
    (finish limit : Nat) where
  indices : List Nat
  bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875
  follows : Follows atTarget base indices initial.machine
  safe : Word.Safe (indices.map atTarget) initial
  result : (Word.execute (indices.map atTarget) initial).machine.x 11 = BitVec.ofNat 64 (min finish limit)
  pc : (Word.execute (indices.map atTarget) initial).machine.pc = base+7556
  gp : ∀ r : Fin 31, r.val ≠ 0 → r.val ≠ 11 → r.val ≠ 8 → r.val ≠ 17 →
    (Word.execute (indices.map atTarget) initial).machine.x r = initial.machine.x r

theorem loop_aux (budget : Nat) (a : EntryInput) (base : Addr) (memory : Mem)
    (finish limit cursor : Nat) (s : FragmentV1Machine.State)
    (enough : finish-cursor < budget) (lower : cursor ≤ finish) (finishN : finish ≤ a.n+47)
    (limitSmall : limit < 2^64) (nSmall : a.n+64 < 2^64)
    (memoryEq : s.machine.mem = memory)
    (before : ∀ i, cursor ≤ i → i < finish → ScanSpec.identKeep memory a.source i = true)
    (stop : ScanSpec.identKeep memory a.source finish = false)
    (constants : Constants s.machine) (readable : SourceReadable a s)
    (source : s.machine.x 1 = a.source) (position : s.machine.x 11 = BitVec.ofNat 64 cursor)
    (bound : s.machine.x 10 = BitVec.ofNat 64 limit) (pc : s.machine.pc = base+7368) :
    Nonempty (LoopWitness a base s finish limit) := by
  induction budget generalizing cursor s with
  | zero => omega
  | succ budget ih =>
    have mask : (Lower.execList blockCode s.machine).x 0 =
        boundaryMask (fun i => ScanSpec.identKeep memory a.source (cursor+i)) := by
      simpa only [memoryEq] using block_mask s.machine constants a.source cursor source position
    by_cases zero : (Lower.execList blockCode s.machine).x 0 = 0
    · have maskZero : boundaryMask (fun i => ScanSpec.identKeep memory a.source (cursor+i)) = 0 := mask.symm.trans zero
      have progress := zero_progress (ScanSpec.identKeep memory a.source) cursor finish lower stop maskZero
      have nextMemory : (afterZero s).machine.mem = memory := by
        funext address
        exact (path_memory zeroIndices s zero_bounds address).1.trans (congrFun memoryEq address)
      have nextSource : (afterZero s).machine.x 1 = a.source :=
        (zero_gp s 1 (by decide) (by decide) (by decide) (by decide)).trans source
      have nextBound : (afterZero s).machine.x 10 = BitVec.ofNat 64 limit :=
        (zero_gp s 10 (by decide) (by decide) (by decide) (by decide)).trans bound
      obtain ⟨tail⟩ := ih (cursor+16) (afterZero s) (by omega) progress nextMemory
        (fun i fromCursor toFinish => before i (by omega) toFinish)
        (zero_constants s constants) (readable_after a s _ readable)
        nextSource (zero_cursor s cursor position) nextBound (zero_pc base s pc zero)
      refine ⟨{
        indices := zeroIndices++tail.indices
        bounds := ?_
        follows := ?_
        safe := ?_
        result := ?_
        pc := ?_
        gp := ?_ }⟩
      · intro index member
        rcases List.mem_append.mp member with first | last
        · exact zero_bounds index first
        · exact tail.bounds index last
      · rw [follows_append]
        exact ⟨zero_follows base s pc zero,by simpa only [afterZero,Word.execute_machine] using tail.follows⟩
      · rw [List.map_append,Word.safe_append]
        exact ⟨zero_safe a s cursor readable source position (by omega),tail.safe⟩
      · simpa only [List.map_append,Word.execute_append,afterZero] using tail.result
      · simpa only [List.map_append,Word.execute_append,afterZero] using tail.pc
      · intro r r0 r5 r8 r17
        simp only [List.map_append,Word.execute_append]
        exact (tail.gp r r0 r5 r8 r17).trans (zero_gp s r r0 r5 r8 r17)
    · have maskNonzero : boundaryMask (fun i => ScanSpec.identKeep memory a.source (cursor+i)) ≠ 0 := by
        rw [←mask]
        exact zero
      have near := loop_near (ScanSpec.identKeep memory a.source) cursor finish lower before maskNonzero
      have distance : (((Lower.execList blockCode s.machine).x 0).ctz >>> 2).toNat = finish-cursor := by
        rw [mask,block_distance _ cursor finish lower before stop]
        omega
      refine ⟨{
        indices := hitIndices
        bounds := hit_bounds
        follows := hit_follows_full base s pc zero
        safe := hit_safe a s cursor readable source position (by omega)
        result := ?_
        pc := hit_pc_full base s pc zero
        gp := hit_gp_full s }⟩
      have hit := hit_cursor s cursor (finish-cursor) limit position distance bound (by omega) limitSmall
      have sum : cursor+(finish-cursor) = finish := by omega
      simpa only [sum,afterHit] using hit

theorem loop (a : EntryInput) (base : Addr) (finish limit cursor : Nat)
    (s : FragmentV1Machine.State) (lower : cursor ≤ finish) (finishN : finish ≤ a.n)
    (limitSmall : limit < 2^64) (nSmall : a.n+64 < 2^64)
    (before : ∀ i, cursor ≤ i → i < finish → ScanSpec.identKeep s.machine.mem a.source i = true)
    (stop : ScanSpec.identKeep s.machine.mem a.source finish = false)
    (constants : Constants s.machine) (readable : SourceReadable a s)
    (source : s.machine.x 1 = a.source) (position : s.machine.x 11 = BitVec.ofNat 64 cursor)
    (bound : s.machine.x 10 = BitVec.ofNat 64 limit) (pc : s.machine.pc = base+7368) :
    Nonempty (LoopWitness a base s finish limit) :=
  loop_aux (finish-cursor+1) a base s.machine.mem finish limit cursor s (by omega)
    lower (by omega) limitSmall nSmall rfl before stop constants readable source position bound pc

#print axioms loop
end SDscan.Split.InlineIdent.Helper
