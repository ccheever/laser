import S4Shape.V2.RootMemory.Frozen
import S4Shape.V2.EntryShape

-- @ref LLP 0002.003#118-s4-the-route — check that the root entry relation really pins the executable continuation.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def pair_variant_todo (entries : EntryPair fn vn visible c d) (todo : List Task) :
    EntryPair fn vn visible c { d with todo := todo } := by
  exact ⟨entries.frozenReady, entries.variantReady, entries.parameterModes,
    entries.frozenBindings, entries.variantBindings, entries.variantBufferDistinct,
    entries.variantPrivateFresh, entries.formals, entries.buffers, entries.constants,
    ⟨entries.cells.owns, entries.cells.rename, entries.cells.injective,
      entries.cells.callers, entries.cells.inouts, entries.cells.bounds,
      entries.cells.values, entries.cells.publicOnly, entries.cells.frozenSeparation,
      entries.cells.variantSeparation⟩, entries.aliases, entries.memory⟩

theorem writable_uninitialized (contract : InputContract p a m)
    (member : r ∈ entryRegions p a) (writable : r.writable = true)
    (inside : r.Contains addr) : entryInitialized p a addr = false := by
  apply Bool.eq_false_iff.mpr
  intro initialized
  obtain ⟨s, smem, checked⟩ := List.any_eq_true.mp initialized
  simp only [Bool.and_eq_true, decide_eq_true_eq] at checked
  have readonly : s.writable = false := by
    cases mode : s.writable <;> simp_all
  have sinside : s.Contains addr := ⟨checked.1.2, checked.2⟩
  have different : r ≠ s := by intro eq; rw [eq, readonly] at writable; contradiction
  have compat := contract.2.2.2.2.2.2.2.1 r member s smem different
  rcases compat with disjoint | image | image
  · rcases disjoint with before | after
    · have := inside.2; have := sinside.1; omega
    · have := sinside.2; have := inside.1; omega
  · have h := image.2.2.2.1
    rw [writable] at h
    contradiction
  · have h := image.2.2.2.2.1
    rw [writable] at h
    contradiction

def levelRegion (a : EntryInput) : Region :=
  ⟨"levels", .levels, a.scratch, 5793*16, 8, true⟩

theorem level_member (a : EntryInput) : levelRegion a ∈ entryRegions lexerS3 a := by
  change levelRegion a ∈ [_ , _, _, levelRegion a, _, _, _] ++ _
  simp

theorem level_zero_contains (a : EntryInput) : (levelRegion a).Contains a.scratch := by
  change a.scratch.toNat ≤ a.scratch.toNat ∧ a.scratch.toNat < a.scratch.toNat + 5793*16
  omega

theorem level_zero_public (a : EntryInput) : Public a a.scratch :=
  ⟨levelRegion a, level_member a, by simp [levelRegion], by simp [levelRegion], level_zero_contains a⟩

theorem frozen_entry_level_uninitialized (pre : RootPre a c) :
    c.state.initialized a.scratch = false := by
  obtain ⟨_, m, contract, start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  rw [canonical]
  exact writable_uninitialized contract (level_member a) rfl (level_zero_contains a)

theorem variant_entry_level_uninitialized (pre : RootPre a c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public a) c d) :
    d.state.initialized a.scratch = false := by
  rw [← (entries.memory _ (level_zero_public a)).2]
  exact frozen_entry_level_uninitialized pre

theorem shape_root_results : shapeRoot.results = List.replicate 3 (.int .w64 .unsigned .size) := by
  simp only [shapeRoot, S4Shape.shapeRoot, scan_results]
  rfl

theorem compact_name (fn : Function) : (Rewrite.compact fn).name = fn.name := by
  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range', List.forIn_pure_yield_eq_foldl]
  rfl

theorem scan_name (fn : Function) : (Rewrite.scanLocals fn).name = fn.name := by
  unfold Rewrite.scanLocals
  simp only [Id.run, Pure.pure, compact_name]

theorem root_callers_nil (ready : FrameReady shapeRoot d) : d.callers = [] := by
  have name : shapeRoot.name = "lex_spans" := by
    simp only [shapeRoot, S4Shape.shapeRoot, scan_name]
    rfl
  have ranks := ready.2.2.2.2.2.2.2.2.2
  cases callers : d.callers with
  | nil => rfl
  | cons caller rest =>
    have impossible := ranks caller (by simp [callers])
    rw [name] at impossible
    have maxRank : callRank caller.frame.function ≤ 4 := by
      unfold callRank
      split <;> omega
    change 4 < callRank caller.frame.function at impossible
    omega

#print axioms pair_variant_todo
#print axioms writable_uninitialized
#print axioms frozen_entry_level_uninitialized
end S4Shape.V2.RootMemory
