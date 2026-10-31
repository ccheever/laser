import SDscan.Split.HelperIdent.Steps

/-! [inferred] A finite, safe, located execution of the exact NEON loop under
its local source context. Entry provenance is deliberately a separate task.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — construct one path carrying control, safety and the least-boundary result together.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure LoopResult (a : EntryInput) (initial : FragmentV1Machine.State)
    (code : List Arm64.Instr) (stop : Nat) : Prop where
  located : Word.Located localImage code initial
  safe : Word.Safe code initial
  readonly : code.all SShape.Split.Values.Scan.readOnly = true
  returned : (Word.execute code initial).machine.pc = initial.entry.input.imageBase+7556
  cursor : ((Word.execute code initial).machine.x 11).toNat = min stop (initial.machine.x 10).toNat
  least : LeastBoundary (identKeep initial.machine.mem a.source)
    (initial.machine.x 11).toNat (a.n+1) stop
  bound : stop ≤ a.n

theorem loop_bounded (fuel : Nat) (a : EntryInput) (nSmall : a.n < 2^64)
    (s : FragmentV1Machine.State) (ready : Constants s.machine)
    (available : SourceAvailable a s) (source : s.machine.x 1 = a.source)
    (lower : (s.machine.x 11).toNat ≤ a.n)
    (lf : byteAt s.machine.mem a.source a.n = 10)
    (pc : s.machine.pc = s.entry.input.imageBase+7368)
    (budget : a.n-(s.machine.x 11).toNat < fuel) :
    ∃ code stop, LoopResult a s code stop := by
  induction fuel generalizing s with
  | zero => omega
  | succ fuel ih =>
    let p := (s.machine.x 11).toNat
    let mask := (Lower.execList probe s.machine).x 0
    have lfSource : byteAt s.machine.mem (s.machine.x 1) a.n = 10 := by rw [source]; exact lf
    by_cases zero : mask = 0
    · have progress : p+16 ≤ a.n := probe_progress s.machine ready a.n lower lfSource zero
      let next := Word.execute moreCode s
      have fields := more_fields s.machine zero
      have next11 : next.machine.x 11 = s.machine.x 11+16 := by rw [Word.execute_machine]; exact fields.2.1
      have number : (next.machine.x 11).toNat = p+16 := by
        rw [next11]
        exact Lower.add_toNat (s.machine.x 11) 16 (by change p+16 < 2^64; omega)
      have nextSource : next.machine.x 1 = a.source := by
        rw [Word.execute_machine,fields.2.2.1]
        exact source
      have nextLimit : next.machine.x 10 = s.machine.x 10 := by rw [Word.execute_machine]; exact fields.2.2.2.1
      have nextReady : Constants next.machine := by rw [Word.execute_machine]; exact fields.2.2.2.2.mpr ready
      have nextPC : next.machine.pc = next.entry.input.imageBase+7368 := by
        rw [Word.execute_machine,fields.1]
        exact pc
      have memory : next.machine.mem = s.machine.mem := readonly_memory s moreCode more_readonly
      have nextLF : byteAt next.machine.mem a.source a.n = 10 := by rw [memory]; exact lf
      obtain ⟨tail,stop,result⟩ := ih next nextReady (readonly_available a s moreCode available more_readonly)
        nextSource (by rw [number]; exact progress) nextLF nextPC (by rw [number]; change a.n-p < fuel+1 at budget; omega)
      have first := more_located_safe a s available source lower pc zero
      refine ⟨moreCode++tail,stop,?_,?_,?_,?_,?_,?_,result.bound⟩
      · exact (Word.located_append localImage moreCode tail s).mpr ⟨first.1,result.located⟩
      · exact (Word.safe_append moreCode tail s).mpr ⟨first.2,result.safe⟩
      · simp only [List.all_append,more_readonly,result.readonly,Bool.and_self]
      · rw [Word.execute_append]
        exact result.returned
      · rw [Word.execute_append,result.cursor,nextLimit]
      · have all : ∀ i, i < 16 → identKeep s.machine.mem a.source (p+i) = true := by
          apply (mask_zero_iff _).mp
          rw [←source,←probe_mask s.machine ready]
          exact zero
        have rest := result.least
        rw [memory,number] at rest
        exact least_block all rest
    · let k := (mask.ctz >>> 2).toNat
      have distance : k = boundary (fun i => identKeep s.machine.mem a.source (p+i)) 0 16 := by
        rw [←source]
        exact probe_distance s.machine ready
      have spec : LeastBoundary (fun i => identKeep s.machine.mem a.source (p+i)) 0 16 k := by
        rw [distance]
        exact boundary_spec _ 0 16 (by omega)
      have klt : k < 16 := by
        have ctz : mask.ctz.toNat < 64 := BitVec.ctz_lt_iff_ne_zero.mpr zero
        dsimp [k]
        rw [BitVec.toNat_ushiftRight,Nat.shiftRight_eq_div_pow]
        omega
      have stopBound : p+k ≤ a.n := probe_hit_bound s.machine ready a.n lower lfSource
      have advanced : (s.machine.x 11+(mask.ctz >>> 2)).toNat = p+k := by
        simpa only [k,p,BitVec.ofNat_toNat,BitVec.setWidth_eq] using
          Lower.add_toNat (s.machine.x 11) k (by change p+k < 2^64; omega)
      have fields := hit_fields s.machine zero
      have actual := hit_located_safe a s available source lower pc zero
      refine ⟨hitCode,p+k,actual.1,actual.2,hit_readonly,?_,?_,?_,stopBound⟩
      · rw [Word.execute_machine,fields.1,pc]
        bv_omega
      · rw [Word.execute_machine,fields.2]
        dsimp only
        by_cases below : p+k < (s.machine.x 10).toNat
        · rw [if_pos (by rw [advanced]; exact below),advanced,Nat.min_eq_left (by omega)]
        · rw [if_neg (by rw [advanced]; exact below),Nat.min_eq_right (by omega)]
      · have shifted := least_shift (identKeep s.machine.mem a.source) p 16 k spec
        exact ⟨by omega,by omega,shifted.2.2.1,fun _ => spec.2.2.2 klt⟩

theorem loop (a : EntryInput) (nSmall : a.n < 2^64)
    (s : FragmentV1Machine.State) (ready : Constants s.machine)
    (available : SourceAvailable a s) (source : s.machine.x 1 = a.source)
    (lower : (s.machine.x 11).toNat ≤ a.n)
    (lf : byteAt s.machine.mem a.source a.n = 10)
    (pc : s.machine.pc = s.entry.input.imageBase+7368) :
    ∃ code stop, LoopResult a s code stop :=
  loop_bounded (a.n+1) a nSmall s ready available source lower lf pc (by omega)

#print axioms loop
end SDscan.Split.HelperIdent
