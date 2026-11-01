import Layout.Dscan.SlicePR.IHPolicy

/-! [inferred] Adapted locally from the dscan native policy traversal; its read field now retains Domain.

[inferred] Instrument the existing terminating helper scan with footprints
on the same witness. Bounds are carried across each actual vector backedge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain loop interiors and the complete rejoin.
-/
namespace Layout.Dscan.SlicePR.IH
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent.Helper
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

structure PolicyLoop (run : Run 1) (slots : List Nat) (base : Addr)
    (initial : FragmentV1Machine.State) (finish limit : Nat)
    extends LoopWitness run.a base initial finish limit where
  footprints : PolicyPath (NativeFootprint run.a slots) (indices.map atTarget) initial

theorem policy_loop_aux (budget : Nat) (run : Run 1) (slots : List Nat) (base : Addr) (memory : Mem)
    (finish limit cursor : Nat) (s : FragmentV1Machine.State)
    (enough : finish-cursor < budget) (lower : cursor ≤ finish) (finishN : finish ≤ run.a.n+47)
    (limitSmall : limit < 2^64) (nSmall : run.a.n+64 < 2^64)
    (memoryEq : s.machine.mem = memory)
    (before : ∀ i, cursor ≤ i → i < finish → ScanSpec.identKeep memory run.a.source i = true)
    (stop : ScanSpec.identKeep memory run.a.source finish = false)
    (constants : Constants s.machine) (readable : SourceReadable run.a s)
    (source : s.machine.x 1 = run.a.source) (position : s.machine.x 11 = BitVec.ofNat 64 cursor)
    (bound : s.machine.x 10 = BitVec.ofNat 64 limit) (pc : s.machine.pc = base+7368) :
    Nonempty (PolicyLoop run slots base s finish limit) := by
  induction budget generalizing cursor s with
  | zero => omega
  | succ budget ih =>
    have mask : (Lower.execList blockCode s.machine).x 0 =
        boundaryMask (fun i => ScanSpec.identKeep memory run.a.source (cursor+i)) := by
      simpa only [memoryEq] using block_mask s.machine constants run.a.source cursor source position
    by_cases zero : (Lower.execList blockCode s.machine).x 0 = 0
    · have maskZero : boundaryMask (fun i => ScanSpec.identKeep memory run.a.source (cursor+i)) = 0 := mask.symm.trans zero
      have progress := zero_progress (ScanSpec.identKeep memory run.a.source) cursor finish lower stop maskZero
      have nextMemory : (afterZero s).machine.mem = memory := by
        funext address
        exact (path_memory zeroIndices s zero_bounds address).1.trans (congrFun memoryEq address)
      have nextSource : (afterZero s).machine.x 1 = run.a.source :=
        (zero_gp s 1 (by decide) (by decide) (by decide) (by decide)).trans source
      have nextBound : (afterZero s).machine.x 10 = BitVec.ofNat 64 limit :=
        (zero_gp s 10 (by decide) (by decide) (by decide) (by decide)).trans bound
      obtain ⟨tail⟩ := ih (cursor+16) (afterZero s) (by omega) progress nextMemory
        (fun i fromCursor toFinish => before i (by omega) toFinish)
        (zero_constants s constants) (readable_after run.a s _ readable)
        nextSource (zero_cursor s cursor position) nextBound (zero_pc base s pc zero)
      refine ⟨{
        indices := zeroIndices++tail.indices
        bounds := ?_
        follows := ?_
        safe := ?_
        result := ?_
        pc := ?_
        gp := ?_
        footprints := ?_ }⟩
      · intro index member
        rcases List.mem_append.mp member with first | last
        · exact zero_bounds index first
        · exact tail.bounds index last
      · rw [follows_append]
        exact ⟨zero_follows base s pc zero,by simpa only [afterZero,Word.execute_machine] using tail.follows⟩
      · rw [List.map_append,Word.safe_append]
        exact ⟨zero_safe run.a s cursor readable source position (by omega),tail.safe⟩
      · simpa only [List.map_append,Word.execute_append,afterZero] using tail.result
      · simpa only [List.map_append,Word.execute_append,afterZero] using tail.pc
      · intro r r0 r5 r8 r17
        simp only [List.map_append,Word.execute_append]
        exact (tail.gp r r0 r5 r8 r17).trans (zero_gp s r r0 r5 r8 r17)
      · rw [List.map_append,policyPath_append]
        exact ⟨zero_footprint run slots s cursor source position (by omega),tail.footprints⟩
    · have maskNonzero : boundaryMask (fun i => ScanSpec.identKeep memory run.a.source (cursor+i)) ≠ 0 := by
        rw [←mask]
        exact zero
      have near := loop_near (ScanSpec.identKeep memory run.a.source) cursor finish lower before maskNonzero
      have distance : (((Lower.execList blockCode s.machine).x 0).ctz >>> 2).toNat = finish-cursor := by
        rw [mask,block_distance _ cursor finish lower before stop]
        omega
      refine ⟨{
        indices := hitIndices
        bounds := hit_bounds
        follows := hit_follows_full base s pc zero
        safe := hit_safe run.a s cursor readable source position (by omega)
        result := ?_
        pc := hit_pc_full base s pc zero
        gp := hit_gp_full s
        footprints := ?_ }⟩
      · have hit := hit_cursor s cursor (finish-cursor) limit position distance bound (by omega) limitSmall
        have sum : cursor+(finish-cursor) = finish := by omega
        simpa only [sum,afterHit] using hit
      · exact hit_footprint run slots s cursor source position (by omega)

structure PolicyScan (run : Run 1) (slots : List Nat) (base : Addr)
    (initial : FragmentV1Machine.State) (start limit : Nat)
    extends ScanWitness run.a base initial start limit where
  footprints : PolicyPath (NativeFootprint run.a slots) (indices.map atTarget) initial

theorem policy_scan_sentinel (run : Run 1) (slots : List Nat) (base : Addr) (s : FragmentV1Machine.State)
    (start limit horizon : Nat) (incoming : SentinelIncoming run.a s start limit horizon)
    (frame : s.machine.x 6 = run.a.frames)
    (pc : s.machine.pc = base+7328) : Nonempty (PolicyScan run slots base s start limit) := by
  by_cases active : start < limit
  · have machineActive : s.machine.x 11 < s.machine.x 10 := by
      rw [incoming.cursor,incoming.limit]
      simp only [BitVec.lt_def,BitVec.toNat_ofNat]
      rw [Nat.mod_eq_of_lt (by have := incoming.startHorizon; have := incoming.horizonBound; have := incoming.small; omega),
        Nat.mod_eq_of_lt incoming.limitSmall]
      exact active
    let finish := Spec.scan (ScanSpec.identKeep s.machine.mem run.a.source) (horizon-start) start
    obtain ⟨least,stop⟩ := scan_least (ScanSpec.identKeep s.machine.mem run.a.source) start horizon incoming.startHorizon
      (ident_sentinel _ _ _ incoming.sentinel)
    have prefixMemory : (afterEntry s).machine.mem = s.machine.mem := by
      funext address
      have frame := path_memory entryIndices s entry_bounds address
      simpa only [entry_code,afterEntry] using frame.1
    have loopPC : (afterEntry s).machine.pc = base+7368 := by
      rw [entry_pc s machineActive,pc]
      bv_omega
    obtain ⟨tail⟩ := policy_loop_aux (finish-start+1) run slots base s.machine.mem finish limit start (afterEntry s)
      (by omega) least.1 (by have := least.2.1; have := incoming.horizonBound; omega)
      incoming.limitSmall incoming.small prefixMemory least.2.2.1 stop (entry_constants s)
      (readable_after run.a s entryCode incoming.readable) ((entry_source s).trans incoming.source)
      ((entry_gp s 11 (by decide)).trans incoming.cursor)
      ((entry_gp s 10 (by decide)).trans incoming.limit) loopPC
    refine ⟨{
      result := min finish limit
      least := least_clamp_stopped _ start limit horizon finish incoming.startLimit least stop
      indices := entryIndices++tail.indices
      bounds := ?_
      follows := ?_
      safe := ?_
      cursor := ?_
      pc := ?_
      gp := ?_
      footprints := ?_ }⟩
    · intro index member
      rcases List.mem_append.mp member with first | last
      · exact entry_bounds index first
      · exact tail.bounds index last
    · rw [follows_append,entry_code]
      exact ⟨entry_follows base s pc machineActive,by simpa only [afterEntry,Word.execute_machine] using tail.follows⟩
    · rw [List.map_append,entry_code,Word.safe_append]
      exact ⟨entry_safe s incoming.home,tail.safe⟩
    · simpa only [List.map_append,entry_code,Word.execute_append,afterEntry] using tail.result
    · simpa only [List.map_append,entry_code,Word.execute_append,afterEntry] using tail.pc
    · intro r r0 r1 r5 r8 r17
      simp only [List.map_append,entry_code,Word.execute_append]
      exact (tail.gp r r0 r5 r8 r17).trans (entry_gp s r r1)
    · rw [List.map_append,entry_code,policyPath_append]
      exact ⟨entry_footprint run slots s frame,tail.footprints⟩
  · have same : start = limit := by have := incoming.startLimit; omega
    have machineInactive : s.machine.x 10 ≤ s.machine.x 11 := by
      rw [incoming.cursor,incoming.limit,same]
      exact Nat.le_refl _
    refine ⟨{
      result := start
      least := ⟨Nat.le_refl _,incoming.startLimit,by intros; omega,by omega⟩
      indices := doneIndices
      bounds := done_bounds
      follows := done_follows base s pc machineInactive
      safe := done_safe s
      cursor := (done_gp s 11).trans incoming.cursor
      pc := ?_
      gp := ?_
      footprints := ?_ }⟩
    · change (Word.execute doneCode s).machine.pc = _
      rw [done_pc s machineInactive,pc]
      bv_omega
    · intro r _ _ _ _ _
      exact done_gp s r
    · exact free_footprint run.a slots doneCode s (by decide +kernel)

theorem policy_scan_padding (run : Run 1) (slots : List Nat) (base : Addr) (s : FragmentV1Machine.State)
    (start limit : Nat) (startLimit : start ≤ limit) (startBound : start ≤ run.a.n+47)
    (limitSmall : limit < 2^64) (small : run.a.n+64 < 2^64)
    (cursor : s.machine.x 11 = BitVec.ofNat 64 start) (bound : s.machine.x 10 = BitVec.ofNat 64 limit)
    (source : s.machine.mem.readLE (s.machine.x 6+0x20e8) 8 = run.a.source)
    (home : AccessAllowed s ⟨true,s.machine.x 6+0x20e8,8⟩) (readable : SourceReadable run.a s)
    (padding : ∀ i, i < 64 → ScanSpec.byteAt s.machine.mem run.a.source (run.a.n+i) = 10)
    (frame : s.machine.x 6 = run.a.frames)
    (pc : s.machine.pc = base+7328) : Nonempty (PolicyScan run slots base s start limit) := by
  have padded : max run.a.n start = run.a.n+(max run.a.n start-run.a.n) := by omega
  apply policy_scan_sentinel run slots base s start limit (max run.a.n start) ?_ frame pc
  refine ⟨startLimit,by omega,by omega,limitSmall,small,cursor,bound,source,home,readable,?_⟩
  rw [padded]
  exact padding _ (by omega)

end Layout.Dscan.SlicePR.IH
