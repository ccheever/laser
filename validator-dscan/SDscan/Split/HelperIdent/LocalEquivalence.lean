import SDscan.Split.HelperIdent.ScalarLoop
import SDscan.Split.HelperIdent.IgnoredMemory

/-! [inferred] Both exact helper bodies reach scalar continuation 1889 with
one least-boundary cursor. Logical limits need not lie before EOF; the LF
sentinel bounds the unclamped vector result independently.
-- @ref LLP 0002.003#34-producers — discharge the semantic changed-loop comparison before contextual assembly.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure LocalResult (run : Run 0) (source target : FragmentV1Machine.State)
    (left right : List Arm64.Instr) : Prop where
  sourceLocated : Word.Located SShape.shapedImage left source
  sourceAllowed : left.all scalarAllowed = true
  targetLocated : Word.Located localImage right target
  targetSafe : Word.Safe right target
  targetReadonly : right.all SShape.Split.Values.Scan.readOnly = true
  sourcePC : (Word.execute left source).machine.pc = source.entry.input.imageBase+(7556#64)
  targetPC : (Word.execute right target).machine.pc = target.entry.input.imageBase+(7556#64)
  cursor : (Word.execute left source).machine.x 11 = (Word.execute right target).machine.x 11

theorem local_equivalence (run : Run 0) (source target : FragmentV1Machine.State)
    (sourceBase : source.machine.x 6 = run.a.frames)
    (sourceDescriptor : source.machine.mem.readLE (source.machine.x 6+(8424#64)) 8 = run.a.source)
    (sourceCapacity : source.machine.mem.readLE (source.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64))
    (targetDescriptor : Descriptor run.a target) (available : SourceAvailable run.a target)
    (cursor : source.machine.x 11 = target.machine.x 11) (limit : source.machine.x 10 = target.machine.x 10)
    (inside : (source.machine.x 11).toNat < (source.machine.x 10).toNat)
    (bound : (source.machine.x 11).toNat ≤ run.a.n)
    (bytes : ∀ k, k < run.a.n+64 → byteAt source.machine.mem run.a.source k = byteAt target.machine.mem run.a.source k)
    (lf : byteAt source.machine.mem run.a.source run.a.n = 10)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+(7328#64))
    (targetPC : target.machine.pc = target.entry.input.imageBase+(7328#64)) :
    ∃ left right, LocalResult run source target left right := by
  obtain ⟨left,leftStop,scalar⟩ := scalar_loop run source sourceBase sourceDescriptor sourceCapacity bound (by omega) lf sourcePC
  obtain ⟨right,rightStop,vector⟩ := body run.a (input_small run.a run.memory run.contract) target available targetDescriptor
    (by rw [←cursor,←limit]; exact inside) (by rw [←cursor]; exact bound)
    (by rw [←bytes run.a.n (by omega)]; exact lf) targetPC
  have least := least_clamp_stopped (limit := (target.machine.x 10).toNat) vector.least (by rw [←cursor,←limit]; omega) (by have := vector.bound; omega)
  have same : ∀ i, i ≤ run.a.n → identKeep target.machine.mem run.a.source i = identKeep source.machine.mem run.a.source i := by
    intro i ib
    unfold identKeep
    rw [←bytes i (by omega),←bytes (i+1) (by omega)]
  have clamped := least_congr_bounded same (by have := vector.bound; omega : min rightStop (target.machine.x 10).toNat ≤ run.a.n) least
  rw [←cursor,←limit] at clamped
  have unique := least_unique scalar.least clamped
  refine ⟨left,right,scalar.located,scalar.allowed,vector.located,vector.safe,vector.readonly,scalar.pc,vector.returned,?_⟩
  apply BitVec.eq_of_toNat_eq
  rw [scalar.cursor,vector.cursor,unique,limit]

theorem local_memory (run : Run 0) (source target : FragmentV1Machine.State) (left right : List Arm64.Instr)
    (result : LocalResult run source target left right) (base : source.machine.x 6 = run.a.frames)
    (related : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) source target) :
    SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) (Word.execute left source) (Word.execute right target) := by
  apply SPromote.MemoryFrame.pair_frame _ source target _ _ related
  · exact Contextual.scalar_memory_frame run.a left source base result.sourceAllowed result.sourceLocated
  · intro address member
    exact SShape.Split.Values.Scan.readOnly_frame right target result.targetReadonly address

#print axioms local_equivalence
#print axioms local_memory
end SDscan.Split.HelperIdent
