import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Scan

/-! [inferred] The local scan needs a nearby readable sentinel, not a bound
on the scalar limit. The cursor-local loads still stay inside the original
64-byte padding contract.
-- @ref LLP 0002.003#118-s4-the-route — spend at most 47 padding bytes before the final overlapping reads.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem least_clamp_stopped (keep : Nat → Bool) (start limit horizon finish : Nat)
    (startLimit : start ≤ limit) (least : ScanSpec.LeastBoundary keep start horizon finish)
    (stopped : keep finish = false) :
    ScanSpec.LeastBoundary keep start limit (min finish limit) := by
  refine ⟨by have := least.1; omega,by omega,?_,?_⟩
  · intro index lower upper
    exact least.2.2.1 index lower (by omega)
  · intro inside
    have equal : min finish limit = finish := by omega
    rw [equal]
    exact stopped

structure SentinelIncoming (a : EntryInput) (s : FragmentV1Machine.State)
    (start limit horizon : Nat) : Prop where
  startLimit : start ≤ limit
  startHorizon : start ≤ horizon
  horizonBound : horizon ≤ a.n+47
  limitSmall : limit < 2^64
  small : a.n+64 < 2^64
  cursor : s.machine.x 11 = BitVec.ofNat 64 start
  limit : s.machine.x 10 = BitVec.ofNat 64 limit
  source : s.machine.mem.readLE (s.machine.x 6+0x20e8) 8 = a.source
  home : AccessAllowed s ⟨true,s.machine.x 6+0x20e8,8⟩
  readable : SourceReadable a s
  sentinel : ScanSpec.byteAt s.machine.mem a.source horizon = 10

theorem scan_sentinel (a : EntryInput) (base : Addr) (s : FragmentV1Machine.State)
    (start limit horizon : Nat) (incoming : SentinelIncoming a s start limit horizon)
    (pc : s.machine.pc = base+7328) : Nonempty (ScanWitness a base s start limit) := by
  by_cases active : start < limit
  · have machineActive : s.machine.x 11 < s.machine.x 10 := by
      rw [incoming.cursor,incoming.limit]
      simp only [BitVec.lt_def,BitVec.toNat_ofNat]
      rw [Nat.mod_eq_of_lt (by have := incoming.startHorizon; have := incoming.horizonBound; have := incoming.small; omega),
        Nat.mod_eq_of_lt incoming.limitSmall]
      exact active
    let finish := Spec.scan (ScanSpec.identKeep s.machine.mem a.source) (horizon-start) start
    obtain ⟨least,stop⟩ := scan_least (ScanSpec.identKeep s.machine.mem a.source) start horizon incoming.startHorizon
      (ident_sentinel _ _ _ incoming.sentinel)
    have prefixMemory : (afterEntry s).machine.mem = s.machine.mem := by
      funext address
      have frame := path_memory entryIndices s entry_bounds address
      simpa only [entry_code,afterEntry] using frame.1
    have loopPC : (afterEntry s).machine.pc = base+7368 := by
      rw [entry_pc s machineActive,pc]
      bv_omega
    obtain ⟨tail⟩ := loop_aux (finish-start+1) a base s.machine.mem finish limit start (afterEntry s)
      (by omega) least.1 (by have := least.2.1; have := incoming.horizonBound; omega)
      incoming.limitSmall incoming.small prefixMemory least.2.2.1 stop (entry_constants s)
      (readable_after a s entryCode incoming.readable) ((entry_source s).trans incoming.source)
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
      gp := ?_ }⟩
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
      gp := ?_ }⟩
    · change (Word.execute doneCode s).machine.pc = _
      rw [done_pc s machineInactive,pc]
      bv_omega
    · intro r _ _ _ _ _
      exact done_gp s r

theorem scan_padding (a : EntryInput) (base : Addr) (s : FragmentV1Machine.State)
    (start limit : Nat) (startLimit : start ≤ limit) (startBound : start ≤ a.n+47)
    (limitSmall : limit < 2^64) (small : a.n+64 < 2^64)
    (cursor : s.machine.x 11 = BitVec.ofNat 64 start) (bound : s.machine.x 10 = BitVec.ofNat 64 limit)
    (source : s.machine.mem.readLE (s.machine.x 6+0x20e8) 8 = a.source)
    (home : AccessAllowed s ⟨true,s.machine.x 6+0x20e8,8⟩) (readable : SourceReadable a s)
    (padding : ∀ i, i < 64 → ScanSpec.byteAt s.machine.mem a.source (a.n+i) = 10)
    (pc : s.machine.pc = base+7328) : Nonempty (ScanWitness a base s start limit) := by
  have padded : max a.n start = a.n+(max a.n start-a.n) := by omega
  apply scan_sentinel a base s start limit (max a.n start) ?_ pc
  refine ⟨startLimit,by omega,by omega,limitSmall,small,cursor,bound,source,home,readable,?_⟩
  rw [padded]
  exact padding _ (by omega)

#print axioms scan_sentinel
#print axioms scan_padding
end SDscan.Split.InlineIdent.Helper
