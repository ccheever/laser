import Layout.Dscan.SlicePR.IILoop
import SDscan.Split.InlineIdent.Sentinel

/-! [inferred] Adapted locally from the dscan native policy traversal; its read field now retains Domain.

[inferred] Policy-carrying entry and total scan, reusing the scalar
sentinel and the existing physical setup, guard and loop exit lemmas.
-- @ref LLP 0002.003#34-producers — include setup and inactive paths in the same local certificate.
-/
namespace Layout.Dscan.SlicePR.II
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem scan_sentinel_with_policy (old : SShape.Run) (slots : List Nat) (base : Addr)
    (s : FragmentV1Machine.State) (start limit horizon : Nat)
    (incoming : SentinelIncoming old.a s start limit horizon)
    (frame : s.machine.x 6 = old.a.frames) (pc : s.machine.pc = base+13440) :
    ∃ witness : ScanWitness old.a base s start limit,
      PolicyPath (NativeFootprint old.a slots) (witness.indices.map atTarget) s := by
  by_cases active : start < limit
  · have machineActive : s.machine.x 5 < s.machine.x 7 := by
      rw [incoming.cursor,incoming.limit]
      simp only [BitVec.lt_def,BitVec.toNat_ofNat]
      rw [Nat.mod_eq_of_lt (by have := incoming.startHorizon; have := incoming.horizonBound; have := incoming.small; omega),
        Nat.mod_eq_of_lt incoming.limitSmall]
      exact active
    let finish := Showcase.Spec.scan (ScanSpec.identKeep s.machine.mem old.a.source) (horizon-start) start
    obtain ⟨least,stop⟩ := scan_least (ScanSpec.identKeep s.machine.mem old.a.source) start horizon incoming.startHorizon
      (ident_sentinel _ _ _ incoming.sentinel)
    have prefixMemory : (afterEntry s).machine.mem = s.machine.mem := by
      funext address
      have preserved := path_memory entryIndices s entry_bounds address
      simpa only [entry_code,afterEntry] using preserved.1
    have loopPC : (afterEntry s).machine.pc = base+13480 := by
      rw [entry_pc s machineActive,pc]
      bv_omega
    obtain ⟨tail,tailPolicy⟩ := loop_with_policy (finish-start+1) old slots base s.machine.mem finish limit start
      (afterEntry s) (by omega) least.1 (by have := least.2.1; have := incoming.horizonBound; omega)
      incoming.limitSmall incoming.small prefixMemory least.2.2.1 stop (entry_constants s)
      (readable_after old.a s entryCode incoming.readable) ((entry_source s).trans incoming.source)
      ((entry_gp s 5 (by decide)).trans incoming.cursor)
      ((entry_gp s 7 (by decide)).trans incoming.limit) loopPC
    refine ⟨{
      result := min finish limit
      least := least_clamp_stopped _ start limit horizon finish incoming.startLimit least stop
      indices := entryIndices++tail.indices
      bounds := ?_
      follows := ?_
      safe := ?_
      cursor := ?_
      pc := ?_
      gp := ?_ },?_⟩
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
    · change PolicyPath (NativeFootprint old.a slots) ((entryIndices++tail.indices).map atTarget) s
      rw [List.map_append,entry_code,policyPath_append]
      exact ⟨entry_policy old slots s frame,tailPolicy⟩
  · have same : start = limit := by have := incoming.startLimit; omega
    have machineInactive : s.machine.x 7 ≤ s.machine.x 5 := by
      rw [incoming.cursor,incoming.limit,same]
      exact Nat.le_refl _
    refine ⟨{
      result := start
      least := ⟨Nat.le_refl _,incoming.startLimit,by intros; omega,by omega⟩
      indices := doneIndices
      bounds := done_bounds
      follows := done_follows base s pc machineInactive
      safe := done_safe s
      cursor := (done_gp s 5).trans incoming.cursor
      pc := ?_
      gp := ?_ },free_policy old.a slots (doneIndices.map atTarget) s (by decide +kernel)⟩
    · change (Word.execute doneCode s).machine.pc = _
      rw [done_pc s machineInactive,pc]
      bv_omega
    · intro r _ _ _ _ _
      exact done_gp s r

theorem scan_padding_with_policy (old : SShape.Run) (slots : List Nat) (base : Addr)
    (s : FragmentV1Machine.State) (start limit : Nat)
    (startLimit : start ≤ limit) (startBound : start ≤ old.a.n+47)
    (limitSmall : limit < 2^64) (small : old.a.n+64 < 2^64)
    (cursor : s.machine.x 5 = BitVec.ofNat 64 start) (bound : s.machine.x 7 = BitVec.ofNat 64 limit)
    (source : s.machine.mem.readLE (s.machine.x 6+0x47c8) 8 = old.a.source)
    (home : AccessAllowed s ⟨true,s.machine.x 6+0x47c8,8⟩) (readable : SourceReadable old.a s)
    (padding : ∀ i, i < 64 → ScanSpec.byteAt s.machine.mem old.a.source (old.a.n+i) = 10)
    (frame : s.machine.x 6 = old.a.frames) (pc : s.machine.pc = base+13440) :
    ∃ witness : ScanWitness old.a base s start limit,
      PolicyPath (NativeFootprint old.a slots) (witness.indices.map atTarget) s := by
  have padded : max old.a.n start = old.a.n+(max old.a.n start-old.a.n) := by omega
  apply scan_sentinel_with_policy old slots base s start limit (max old.a.n start) ?_ frame pc
  refine ⟨startLimit,by omega,by omega,limitSmall,small,cursor,bound,source,home,readable,?_⟩
  rw [padded]
  exact padding _ (by omega)

end Layout.Dscan.SlicePR.II
