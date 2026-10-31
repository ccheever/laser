import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Entry

/-! [inferred] Complete local substitution from word 1832 to word 1889.
The incoming context remains an obligation of whole-program prefix replay.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep contextual assumptions explicit.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure Incoming (a : EntryInput) (s : FragmentV1Machine.State) (start limit : Nat) : Prop where
  startLimit : start ≤ limit
  limitN : limit ≤ a.n
  small : a.n+64 < 2^64
  cursor : s.machine.x 11 = BitVec.ofNat 64 start
  limit : s.machine.x 10 = BitVec.ofNat 64 limit
  source : s.machine.mem.readLE (s.machine.x 6+0x20e8) 8 = a.source
  home : AccessAllowed s ⟨true,s.machine.x 6+0x20e8,8⟩
  readable : SourceReadable a s
  padding : ScanSpec.byteAt s.machine.mem a.source a.n = 10

structure ScanWitness (a : EntryInput) (base : Addr) (initial : FragmentV1Machine.State)
    (start limit : Nat) where
  result : Nat
  least : ScanSpec.LeastBoundary (ScanSpec.identKeep initial.machine.mem a.source) start limit result
  indices : List Nat
  bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875
  follows : Follows atTarget base indices initial.machine
  safe : Word.Safe (indices.map atTarget) initial
  cursor : (Word.execute (indices.map atTarget) initial).machine.x 11 = BitVec.ofNat 64 result
  pc : (Word.execute (indices.map atTarget) initial).machine.pc = base+7556
  gp : ∀ r : Fin 31, r.val ≠ 0 → r.val ≠ 1 → r.val ≠ 11 → r.val ≠ 8 → r.val ≠ 17 →
    (Word.execute (indices.map atTarget) initial).machine.x r = initial.machine.x r

theorem scan (a : EntryInput) (base : Addr) (s : FragmentV1Machine.State) (start limit : Nat)
    (incoming : Incoming a s start limit) (pc : s.machine.pc = base+7328) :
    Nonempty (ScanWitness a base s start limit) := by
  by_cases active : start < limit
  · have machineActive : s.machine.x 11 < s.machine.x 10 := by
      rw [incoming.cursor,incoming.limit]
      simp only [BitVec.lt_def,BitVec.toNat_ofNat]
      rw [Nat.mod_eq_of_lt (by have := incoming.limitN; have := incoming.small; omega),
        Nat.mod_eq_of_lt (by have := incoming.limitN; have := incoming.small; omega)]
      exact active
    let finish := Spec.scan (ScanSpec.identKeep s.machine.mem a.source) (a.n-start) start
    have initialBound : start ≤ a.n := by have := incoming.startLimit; have := incoming.limitN; omega
    obtain ⟨least,stop⟩ := scan_least (ScanSpec.identKeep s.machine.mem a.source) start a.n initialBound
      (ident_sentinel _ _ _ incoming.padding)
    have prefixMemory : (afterEntry s).machine.mem = s.machine.mem := by
      funext address
      have frame := path_memory entryIndices s entry_bounds address
      simpa only [entry_code,afterEntry] using frame.1
    have loopPC : (afterEntry s).machine.pc = base+7368 := by
      rw [entry_pc s machineActive,pc]
      bv_omega
    obtain ⟨tail⟩ := loop_aux (finish-start+1) a base s.machine.mem finish limit start (afterEntry s)
      (by omega) least.1 (by have := least.2.1; omega) (by have := incoming.limitN; have := incoming.small; omega)
      incoming.small prefixMemory least.2.2.1 stop (entry_constants s)
      (readable_after a s entryCode incoming.readable) ((entry_source s).trans incoming.source)
      ((entry_gp s 11 (by decide)).trans incoming.cursor)
      ((entry_gp s 10 (by decide)).trans incoming.limit) loopPC
    refine ⟨{
      result := min finish limit
      least := least_clamp _ start limit a.n finish incoming.startLimit incoming.limitN least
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

theorem ScanWitness.decoded {a base s start limit} (witness : ScanWitness a base s start limit)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) s)
    (baseEq : s.entry.input.imageBase = base) :
    Word.Decodes (witness.indices.map atTarget) s ∧
      Word.InCode (after 1).toArtifact (witness.indices.map atTarget) s := by
  apply fetched_of_follows witness.indices s runtime
  · rw [baseEq]
    exact witness.follows
  · exact witness.bounds
  · exact witness.safe

theorem ScanWitness.memory {a base s start limit} (witness : ScanWitness a base s start limit) :
    ∀ address, (Word.execute (witness.indices.map atTarget) s).machine.mem address = s.machine.mem address ∧
      (Word.execute (witness.indices.map atTarget) s).initialized address = s.initialized address :=
  path_memory witness.indices s witness.bounds

#print axioms scan
end SDscan.Split.InlineIdent.Helper
