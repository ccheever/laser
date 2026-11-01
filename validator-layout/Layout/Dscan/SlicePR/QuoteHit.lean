import Layout.Dscan.SlicePR.QuoteBlocks

/-! [inferred] The hit byte lies inside the same public sixteen-byte load.
The guard may change the cursor; its checked distance keeps the byte in
that original range.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — account for the scalar hit load as well as the vector probe.
-/
namespace Layout.Dscan.SlicePR.QuoteReads
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan.Split.Quote
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem hit_load_policy (a : EntryInput) (slots : List Nat) (state : FragmentV1Machine.State)
    (domain : KeptDomain a (state.machine.x 1+state.machine.x 11)) :
    PolicyPath (ReadFootprint a slots) hitLoad state := by
  change ReadGuard a (.memory true .b 4 1 (.reg 11 .uxtx 0)) state ∧ _
  refine ⟨?_,quiet_policy a slots _ (by decide +kernel) _⟩
  intro size rt rn mode actual _ordinary byte small
  cases actual
  have zero : byte = 0 := by change byte < 1 at small; omega
  subst byte
  apply read_of_kept
  simpa [Arm64.address,Arm64.State.readX,Arm64.extend] using domain

theorem hit_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n)
    (distance : (((state.machine.x 0).reverse.clz >>> 2)).toNat < 16) :
    PolicyPath (ReadFootprint run.a slots) hit state := by
  have split : hit = hitGuard++hitLoad := rfl
  rw [split,policyPath_append]
  refine ⟨quiet_policy run.a slots hitGuard (by decide +kernel) state,?_⟩
  apply hit_load_policy
  rw [Word.execute_machine,(hit_guard_value state.machine).1,
    (hit_guard_value state.machine).2.2 1 (by decide) (by decide),source,←BitVec.add_assoc]
  have domain := quote_qload_public run (state.machine.x 11).toNat bound
    (((state.machine.x 0).reverse.clz >>> 2)).toNat distance
  simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using domain

theorem probe_hit_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n)
    (quote : state.machine.v 1 = splat 34) (escape : state.machine.v 2 = splat 92)
    (lf : state.machine.v 3 = splat 10)
    (short : blockBoundary (state.machine.mem.readLE (state.machine.x 1+state.machine.x 11) 16) < 16) :
    PolicyPath (ReadFootprint run.a slots) probeHit state := by
  rw [probeHit,policyPath_append,policyPath_append]
  refine ⟨⟨classify_policy run slots state source bound,
    quiet_policy run.a slots [vector 4407] (by decide +kernel) _⟩,?_⟩
  let middle := Word.execute (classify++[vector 4407]) state
  have pointer : middle.machine.x 1 = state.machine.x 1 := by
    change (execList classify state.machine).x 1 = state.machine.x 1
    exact (classify_frame state.machine).2.2.2.2.1 1 (by decide) (by decide)
  have cursor : middle.machine.x 11 = state.machine.x 11 := by
    change (execList classify state.machine).x 11 = state.machine.x 11
    exact (classify_frame state.machine).2.2.2.2.1 11 (by decide) (by decide)
  have maskValue : middle.machine.x 0 = mask
      (state.machine.mem.readLE (state.machine.x 1+state.machine.x 11) 16) := by
    change (execList classify state.machine).x 0 = _
    exact classify_mask state.machine quote escape lf
  apply hit_policy run slots middle (pointer.trans source)
  · rw [cursor]
    exact bound
  · rw [maskValue,blockBoundary_distance]
    exact short

end Layout.Dscan.SlicePR.QuoteReads
