import Layout.Dscan.SlicePR.IIPolicy

/-! [inferred] Adapted locally from the dscan native policy traversal; its read field now retains Domain.

[inferred] Instrument the existing decreasing-distance NEON loop with
the policy of its actual zero-mask and hit paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep the loop witness and its interior policy on one instruction list.
-/
namespace Layout.Dscan.SlicePR.II
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem loop_with_policy (budget : Nat) (old : SShape.Run) (slots : List Nat)
    (base : Addr) (memory : Mem) (finish limit cursor : Nat) (s : FragmentV1Machine.State)
    (enough : finish-cursor < budget) (lower : cursor ≤ finish) (finishN : finish ≤ old.a.n+47)
    (limitSmall : limit < 2^64) (nSmall : old.a.n+64 < 2^64)
    (memoryEq : s.machine.mem = memory)
    (before : ∀ i, cursor ≤ i → i < finish → ScanSpec.identKeep memory old.a.source i = true)
    (stop : ScanSpec.identKeep memory old.a.source finish = false)
    (constants : Constants s.machine) (readable : SourceReadable old.a s)
    (source : s.machine.x 1 = old.a.source) (position : s.machine.x 5 = BitVec.ofNat 64 cursor)
    (bound : s.machine.x 7 = BitVec.ofNat 64 limit) (pc : s.machine.pc = base+13480) :
    ∃ witness : LoopWitness old.a base s finish limit,
      PolicyPath (NativeFootprint old.a slots) (witness.indices.map atTarget) s := by
  induction budget generalizing cursor s with
  | zero => omega
  | succ budget ih =>
    have mask : (Lower.execList blockCode s.machine).x 0 =
        boundaryMask (fun i => ScanSpec.identKeep memory old.a.source (cursor+i)) := by
      simpa only [memoryEq] using block_mask s.machine constants old.a.source cursor source position
    by_cases zero : (Lower.execList blockCode s.machine).x 0 = 0
    · have maskZero : boundaryMask (fun i => ScanSpec.identKeep memory old.a.source (cursor+i)) = 0 :=
        mask.symm.trans zero
      have progress := zero_progress (ScanSpec.identKeep memory old.a.source) cursor finish lower stop maskZero
      have nextMemory : (afterZero s).machine.mem = memory := by
        funext address
        exact (path_memory zeroIndices s zero_bounds address).1.trans (congrFun memoryEq address)
      have nextSource : (afterZero s).machine.x 1 = old.a.source :=
        (zero_gp s 1 (by decide) (by decide) (by decide) (by decide)).trans source
      have nextBound : (afterZero s).machine.x 7 = BitVec.ofNat 64 limit :=
        (zero_gp s 7 (by decide) (by decide) (by decide) (by decide)).trans bound
      obtain ⟨tail,tailPolicy⟩ := ih (cursor+16) (afterZero s) (by omega) progress nextMemory
        (fun i fromCursor toFinish => before i (by omega) toFinish)
        (zero_constants s constants) (readable_after old.a s _ readable)
        nextSource (zero_cursor s cursor position) nextBound (zero_pc base s pc zero)
      refine ⟨{
        indices := zeroIndices++tail.indices
        bounds := ?_
        follows := ?_
        safe := ?_
        result := ?_
        pc := ?_
        gp := ?_ },?_⟩
      · intro index member
        rcases List.mem_append.mp member with first | last
        · exact zero_bounds index first
        · exact tail.bounds index last
      · rw [follows_append]
        exact ⟨zero_follows base s pc zero,by simpa only [afterZero,Word.execute_machine] using tail.follows⟩
      · rw [List.map_append,Word.safe_append]
        exact ⟨zero_safe old.a s cursor readable source position (by omega),tail.safe⟩
      · simpa only [List.map_append,Word.execute_append,afterZero] using tail.result
      · simpa only [List.map_append,Word.execute_append,afterZero] using tail.pc
      · intro r r0 r5 r8 r17
        simp only [List.map_append,Word.execute_append]
        exact (tail.gp r r0 r5 r8 r17).trans (zero_gp s r r0 r5 r8 r17)
      · change PolicyPath (NativeFootprint old.a slots) ((zeroIndices++tail.indices).map atTarget) s
        rw [List.map_append,policyPath_append]
        exact ⟨zero_policy old slots s cursor source position (by omega),tailPolicy⟩
    · have maskNonzero : boundaryMask (fun i => ScanSpec.identKeep memory old.a.source (cursor+i)) ≠ 0 := by
        rw [←mask]
        exact zero
      have near := loop_near (ScanSpec.identKeep memory old.a.source) cursor finish lower before maskNonzero
      have distance : (((Lower.execList blockCode s.machine).x 0).ctz >>> 2).toNat = finish-cursor := by
        rw [mask,block_distance _ cursor finish lower before stop]
        omega
      refine ⟨{
        indices := hitIndices
        bounds := hit_bounds
        follows := hit_follows_full base s pc zero
        safe := hit_safe old.a s cursor readable source position (by omega)
        result := ?_
        pc := hit_pc_full base s pc zero
        gp := hit_gp_full s },hit_policy old slots s cursor source position (by omega)⟩
      have hit := hit_cursor s cursor (finish-cursor) limit position distance bound (by omega) limitSmall
      have sum : cursor+(finish-cursor) = finish := by omega
      simpa only [sum,afterHit] using hit

end Layout.Dscan.SlicePR.II
