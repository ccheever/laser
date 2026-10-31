import SDscan.Split.HelperIdent.Outside

/-! [inferred] Cover both the nonempty scan and the limit guard, without
requiring that the incoming cursor lies below its logical bound.
-- @ref LLP 0002.003#34-producers — close every local helper entry case.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem all_local_equivalence (run : Run 0) (source target : FragmentV1Machine.State)
    (sourceBase : source.machine.x 6 = run.a.frames)
    (sourceDescriptor : source.machine.mem.readLE (source.machine.x 6+(8424#64)) 8 = run.a.source)
    (sourceCapacity : source.machine.mem.readLE (source.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64))
    (targetDescriptor : Descriptor run.a target) (available : SourceAvailable run.a target)
    (cursor : source.machine.x 11 = target.machine.x 11) (limit : source.machine.x 10 = target.machine.x 10)
    (bound : (source.machine.x 11).toNat ≤ run.a.n)
    (bytes : ∀ k, k < run.a.n+64 → byteAt source.machine.mem run.a.source k = byteAt target.machine.mem run.a.source k)
    (lf : byteAt source.machine.mem run.a.source run.a.n = 10)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+(7328#64))
    (targetPC : target.machine.pc = target.entry.input.imageBase+(7328#64)) :
    ∃ left right, LocalResult run source target left right := by
  by_cases inside : (source.machine.x 11).toNat < (source.machine.x 10).toNat
  · exact local_equivalence run source target sourceBase sourceDescriptor sourceCapacity targetDescriptor available cursor limit inside bound bytes lf sourcePC targetPC
  · have outside : (source.machine.x 10).toNat ≤ (source.machine.x 11).toNat := by omega
    have scalar := scalar_guard_segment source sourcePC
    have vector := outside_result target (by rw [←cursor,←limit]; exact outside) targetPC
    refine ⟨scalarGuard,outsideCode,scalar.located,scalar.allowed,vector.1,vector.2.1,vector.2.2.1,?_,vector.2.2.2.1,?_⟩
    · simpa only [outside,↓reduceIte] using scalar.pc
    · rw [scalar.cursor,vector.2.2.2.2]
      exact cursor

#print axioms all_local_equivalence
end SDscan.Split.HelperIdent
